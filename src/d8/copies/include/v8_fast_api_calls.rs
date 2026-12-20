// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionArgUnwrap_5, CFunctionArgUnwrap_6, CFunctionBuilder,
    CFunctionBuilderWithFunctionF64CTypeInfoBuilder, CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectF64,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectVoid,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Bool,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsValueBool,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsValueF64, CFunctionBuilderWithFunctionFastApiCallbackOptionsVoid,
    CFunctionBuilderWithFunctionI32CTypeInfoBuilderI32, CFunctionBuilderWithFunctionI32CTypeInfoBuilderNone,
    CFunctionBuilderWithFunctionI32CTypeInfoBuilderObject, CFunctionBuilderWithFunctionI32CTypeInfoBuilderObjectNone,
    CFunctionBuilderWithFunctionI32FastApiCallbackOptions, CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderBoolNone,
    CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize, CFunctionBuilderWithFunctionObjectCTypeInfoBuilder,
    CFunctionBuilderWithFunctionU32CTypeInfoBuilderF64,
    CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsI32,
    CFunctionBuilderWithFunctionU32CTypeInfoBuilderNone, CFunctionBuilderWithFunctionU32CTypeInfoBuilderObject,
    CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderBoolNone, CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize,
    CFunctionBuilderWithFunctionVoidCTypeInfoBuilder, CFunctionBuilderWithFunctionVoidPtrFastApiCallbackOptions,
    CFunctionInfo, CFunctionInfoImplF64CTypeInfoBuilder, CFunctionInfoImplFastApiCallbackOptionsF32Number_2,
    CFunctionInfoImplFastApiCallbackOptionsF64Number_2, CFunctionInfoImplFastApiCallbackOptionsObjectBigInt,
    CFunctionInfoImplFastApiCallbackOptionsObjectBigInt_2, CFunctionInfoImplFastApiCallbackOptionsObjectNumber,
    CFunctionInfoImplFastApiCallbackOptionsObjectNumber_2, CFunctionInfoImplFastApiCallbackOptionsU32Bool,
    CFunctionInfoImplFastApiCallbackOptionsU32Bool_2, CFunctionInfoImplFastApiCallbackOptionsValueBool,
    CFunctionInfoImplFastApiCallbackOptionsValueBool_2, CFunctionInfoImplFastApiCallbackOptionsValueF64,
    CFunctionInfoImplFastApiCallbackOptionsValueF64_2, CFunctionInfoImplFastApiCallbackOptionsVoidBigInt,
    CFunctionInfoImplFastApiCallbackOptionsVoidNumber, CFunctionInfoImplI32CTypeInfoBuilderI32BigInt,
    CFunctionInfoImplI32CTypeInfoBuilderI32Number, CFunctionInfoImplI32CTypeInfoBuilderNone,
    CFunctionInfoImplI32CTypeInfoBuilderObjectBigInt, CFunctionInfoImplI32CTypeInfoBuilderObjectNumber,
    CFunctionInfoImplI32CTypeInfoBuilderObjectNumber_2, CFunctionInfoImplI32CTypeInfoBuilderU32,
    CFunctionInfoImplI32FastApiCallbackOptionsBigInt, CFunctionInfoImplI32FastApiCallbackOptionsNumber,
    CFunctionInfoImplIsizeCTypeInfoBuilderBigInt, CFunctionInfoImplIsizeCTypeInfoBuilderNumberBool,
    CFunctionInfoImplIsizeCTypeInfoBuilderNumberIsize, CFunctionInfoImplObject,
    CFunctionInfoImplObjectCTypeInfoBuilderBigInt, CFunctionInfoImplObjectCTypeInfoBuilderNumber,
    CFunctionInfoImplU32CTypeInfoBuilderF64BigInt, CFunctionInfoImplU32CTypeInfoBuilderF64Number,
    CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsBigInt,
    CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsNumber, CFunctionInfoImplU32CTypeInfoBuilderI32,
    CFunctionInfoImplU32CTypeInfoBuilderNone, CFunctionInfoImplU32CTypeInfoBuilderObjectBigInt,
    CFunctionInfoImplU32CTypeInfoBuilderObjectNumber, CFunctionInfoImplUsizeCTypeInfoBuilderBigInt,
    CFunctionInfoImplUsizeCTypeInfoBuilderNumberBool, CFunctionInfoImplUsizeCTypeInfoBuilderNumberUsize,
    CFunctionInfoImplVoidCTypeInfoBuilderBigInt, CFunctionInfoImplVoidCTypeInfoBuilderNumber,
    CFunctionInfoImplVoidPtrBigIntFastApiCallbackOptions, CFunctionInfoImplVoidPtrNumberFastApiCallbackOptions,
    CTypeInfoBuilderNone, CTypeInfoFlags, FastApiCallbackOptions, Int64Representation, TypeInfoHelperBool,
    TypeInfoHelperF32, TypeInfoHelperF64, TypeInfoHelperFastApiCallbackOptions, TypeInfoHelperFastOneByteString,
    TypeInfoHelperI32, TypeInfoHelperIsize, TypeInfoHelperObject, TypeInfoHelperU32, TypeInfoHelperUsize,
    TypeInfoHelperValue, TypeInfoHelperVoid, TypeInfoHelperVoidPtr,
};

impl CFunction {
    #[inline]
    pub unsafe fn make_6(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: Int64Representation,
    ) -> Self {
        let result = CFunctionArgUnwrap_5::make_fn(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn make_7(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: Int64Representation,
    ) -> Self {
        let result = CFunctionArgUnwrap_6::make_fn_2(func, int64_rep);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionU32CTypeInfoBuilderI32 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionI32CTypeInfoBuilderU32 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionObject {
    pub fn_: *const rt::c_void,
}

impl CFunctionBuilderWithFunctionU32CTypeInfoBuilderI32 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }

    #[inline]
    pub unsafe fn build_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderI32::<{ Int64Representation::BigInt as u8 }>::construct(
                BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_BIGINT.p(),
            );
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
            CFunctionInfoImplU32CTypeInfoBuilderI32::<{ Int64Representation::Number as u8 }>::construct(
                BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_NUMBER.p(),
            );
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

impl CFunctionBuilderWithFunctionI32CTypeInfoBuilderU32 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }

    #[inline]
    pub unsafe fn build_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_U32_GUARD.begin() {
            CFunctionInfoImplI32CTypeInfoBuilderU32::<{ Int64Representation::BigInt as u8 }>::construct(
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
            CFunctionInfoImplI32CTypeInfoBuilderU32::<{ Int64Representation::Number as u8 }>::construct(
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
            CFunctionInfoImplObject::<{ Int64Representation::BigInt as u8 }>::construct(BUILD_INSTANCE_BIGINT.p());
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
            CFunctionInfoImplObject::<{ Int64Representation::Number as u8 }>::construct(BUILD_INSTANCE_NUMBER.p());
            BUILD_INSTANCE_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionI32CTypeInfoBuilderNone {
    #[inline]
    pub unsafe fn build_f64(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_I32_GUARD.begin() {
            CFunctionInfoImplI32CTypeInfoBuilderNone::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperF64,
                TypeInfoHelperI32,
            >(BUILD_INSTANCE_F64_I32.p());
            BUILD_INSTANCE_F64_I32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_I32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderBoolNone {
    #[inline]
    pub unsafe fn build_f64(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_ISIZE_GUARD.begin() {
            CFunctionInfoImplIsizeCTypeInfoBuilderNumberBool::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperF64,
                TypeInfoHelperIsize,
            >(BUILD_INSTANCE_F64_ISIZE.p());
            BUILD_INSTANCE_F64_ISIZE_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_ISIZE.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionU32CTypeInfoBuilderNone {
    #[inline]
    pub unsafe fn build_f64(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_U32_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderNone::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperF64,
                TypeInfoHelperU32,
            >(BUILD_INSTANCE_F64_U32.p());
            BUILD_INSTANCE_F64_U32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_U32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderBoolNone {
    #[inline]
    pub unsafe fn build_f64(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_USIZE_GUARD.begin() {
            CFunctionInfoImplUsizeCTypeInfoBuilderNumberBool::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperF64,
                TypeInfoHelperUsize,
            >(BUILD_INSTANCE_F64_USIZE.p());
            BUILD_INSTANCE_F64_USIZE_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_USIZE.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Bool {
    #[inline]
    pub unsafe fn build_u32_bool_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsU32Bool::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperObject,
                TypeInfoHelperU32,
            >(BUILD_INSTANCE_U32_BIGINT.p());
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
            CFunctionInfoImplFastApiCallbackOptionsU32Bool_2::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperObject,
                TypeInfoHelperU32,
            >(BUILD_INSTANCE_U32_NUMBER.p());
            BUILD_INSTANCE_U32_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsValueBool {
    #[inline]
    pub unsafe fn build_value_bool_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_BIGINT_BOOL_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsValueBool::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperObject,
                TypeInfoHelperValue,
            >(BUILD_INSTANCE_VALUE_BIGINT_BOOL.p());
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
            CFunctionInfoImplFastApiCallbackOptionsValueBool_2::construct::<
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

impl CFunctionBuilderWithFunctionVoidCTypeInfoBuilder {
    #[inline]
    pub unsafe fn build_void_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VOID_BIGINT_BOOL_GUARD.begin() {
            CFunctionInfoImplVoidCTypeInfoBuilderBigInt::construct::<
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
            CFunctionInfoImplVoidCTypeInfoBuilderNumber::construct::<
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

impl CFunctionBuilderWithFunctionF64CTypeInfoBuilder<CTypeInfoBuilderNone<i32, { CTypeInfoFlags::ClampBit as u8 }>> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_I32_GUARD.begin() {
            CFunctionInfoImplF64CTypeInfoBuilder::<CTypeInfoBuilderNone<i32, { CTypeInfoFlags::ClampBit as u8 }>>::construct::<TypeInfoHelperI32>(BUILD_INSTANCE_BOOL_I32.p());
            BUILD_INSTANCE_BOOL_I32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_I32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionF64CTypeInfoBuilder<CTypeInfoBuilderNone<isize, { CTypeInfoFlags::ClampBit as u8 }>> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_ISIZE_GUARD.begin() {
            CFunctionInfoImplF64CTypeInfoBuilder::<CTypeInfoBuilderNone<isize, { CTypeInfoFlags::ClampBit as u8 }>>::construct::<TypeInfoHelperIsize>(BUILD_INSTANCE_BOOL_ISIZE.p());
            BUILD_INSTANCE_BOOL_ISIZE_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_ISIZE.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionF64CTypeInfoBuilder<CTypeInfoBuilderNone<u32, { CTypeInfoFlags::ClampBit as u8 }>> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_U32_GUARD.begin() {
            CFunctionInfoImplF64CTypeInfoBuilder::<CTypeInfoBuilderNone<u32, { CTypeInfoFlags::ClampBit as u8 }>>::construct::<TypeInfoHelperU32>(BUILD_INSTANCE_BOOL_U32.p());
            BUILD_INSTANCE_BOOL_U32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_U32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionF64CTypeInfoBuilder<CTypeInfoBuilderNone<usize, { CTypeInfoFlags::ClampBit as u8 }>> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_USIZE_GUARD.begin() {
            CFunctionInfoImplF64CTypeInfoBuilder::<CTypeInfoBuilderNone<usize, { CTypeInfoFlags::ClampBit as u8 }>>::construct::<TypeInfoHelperUsize>(BUILD_INSTANCE_BOOL_USIZE.p());
            BUILD_INSTANCE_BOOL_USIZE_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_USIZE.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionU32CTypeInfoBuilderF64 {
    #[inline]
    pub unsafe fn build_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_F32_BIGINT_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderF64BigInt::construct::<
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
            CFunctionInfoImplU32CTypeInfoBuilderF64Number::construct::<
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

impl CFunctionBuilderWithFunctionU32CTypeInfoBuilderObject {
    #[inline]
    pub unsafe fn build_usize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_F32_BIGINT_2_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderObjectBigInt::construct::<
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
            CFunctionInfoImplU32CTypeInfoBuilderObjectNumber::construct::<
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

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectF64 {
    #[inline]
    pub unsafe fn build_object_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_OBJECT_BIGINT_F64_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsObjectBigInt::construct::<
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
            CFunctionInfoImplFastApiCallbackOptionsObjectNumber::construct::<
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

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsValueF64 {
    #[inline]
    pub unsafe fn build_value_f64_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_BIGINT_F64_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsValueF64::construct::<
                TypeInfoHelperF64,
                TypeInfoHelperObject,
                TypeInfoHelperValue,
            >(BUILD_INSTANCE_VALUE_BIGINT_F64.p());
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
            CFunctionInfoImplFastApiCallbackOptionsValueF64_2::construct::<
                TypeInfoHelperF64,
                TypeInfoHelperObject,
                TypeInfoHelperValue,
            >(BUILD_INSTANCE_VALUE_NUMBER_F64.p());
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

impl CFunctionBuilderWithFunctionI32CTypeInfoBuilderObjectNone {
    #[inline]
    pub unsafe fn build_none(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_2_GUARD.begin() {
            CFunctionInfoImplI32CTypeInfoBuilderObjectNumber::construct::<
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

impl CFunctionBuilderWithFunctionI32CTypeInfoBuilderI32 {
    #[inline]
    pub unsafe fn build_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            CFunctionInfoImplI32CTypeInfoBuilderI32BigInt::construct::<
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
            CFunctionInfoImplI32CTypeInfoBuilderI32Number::construct::<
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

impl CFunctionBuilderWithFunctionI32CTypeInfoBuilderObject {
    #[inline]
    pub unsafe fn build_u32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_3_GUARD.begin() {
            CFunctionInfoImplI32CTypeInfoBuilderObjectBigInt::construct::<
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
            CFunctionInfoImplI32CTypeInfoBuilderObjectNumber_2::construct::<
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

impl CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsI32 {
    #[inline]
    pub unsafe fn build_i32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_BIGINT_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsBigInt::construct::<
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
            CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsNumber::construct::<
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

impl CFunctionBuilderWithFunctionI32FastApiCallbackOptions {
    #[inline]
    pub unsafe fn build_fast_api_callback_options_i32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_I32_GUARD.begin() {
            CFunctionInfoImplI32FastApiCallbackOptionsBigInt::construct::<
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
            CFunctionInfoImplI32FastApiCallbackOptionsNumber::construct::<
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

impl CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize {
    #[inline]
    pub unsafe fn build_isize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_ISIZE_BIGINT_GUARD.begin() {
            CFunctionInfoImplIsizeCTypeInfoBuilderBigInt::construct::<
                TypeInfoHelperIsize,
                TypeInfoHelperIsize,
                TypeInfoHelperIsize,
            >(BUILD_INSTANCE_ISIZE_BIGINT.p());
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
            CFunctionInfoImplIsizeCTypeInfoBuilderNumberIsize::construct::<
                TypeInfoHelperIsize,
                TypeInfoHelperIsize,
                TypeInfoHelperIsize,
            >(BUILD_INSTANCE_ISIZE_NUMBER.p());
            BUILD_INSTANCE_ISIZE_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_ISIZE_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize {
    #[inline]
    pub unsafe fn build_usize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_USIZE_BIGINT_GUARD.begin() {
            CFunctionInfoImplUsizeCTypeInfoBuilderBigInt::construct::<
                TypeInfoHelperUsize,
                TypeInfoHelperUsize,
                TypeInfoHelperUsize,
            >(BUILD_INSTANCE_USIZE_BIGINT.p());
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
            CFunctionInfoImplUsizeCTypeInfoBuilderNumberUsize::construct::<
                TypeInfoHelperUsize,
                TypeInfoHelperUsize,
                TypeInfoHelperUsize,
            >(BUILD_INSTANCE_USIZE_NUMBER.p());
            BUILD_INSTANCE_USIZE_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_USIZE_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionVoidPtrFastApiCallbackOptions {
    #[inline]
    pub unsafe fn build_fast_api_callback_options_void_ptr_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplVoidPtrBigIntFastApiCallbackOptions::construct::<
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
    pub unsafe fn build_fast_api_callback_options_void_ptr_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_VOID_GUARD.begin() {
            CFunctionInfoImplVoidPtrNumberFastApiCallbackOptions::construct::<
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

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsVoid {
    #[inline]
    pub unsafe fn build_void_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VOID_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsVoidBigInt::construct::<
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
            CFunctionInfoImplFastApiCallbackOptionsVoidNumber::construct::<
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

impl CFunctionBuilderWithFunctionObjectCTypeInfoBuilder {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT_GUARD.begin() {
            CFunctionInfoImplObjectCTypeInfoBuilderBigInt::construct::<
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
            CFunctionInfoImplObjectCTypeInfoBuilderNumber::construct::<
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

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void {
    #[inline]
    pub unsafe fn build_f64_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsF64Number_2::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperF64,
            >(BUILD_INSTANCE_F64_FAST_API_CALLBACK_OPTIONS.p());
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

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void {
    #[inline]
    pub unsafe fn build_f32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F32_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsF32Number_2::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperF32,
            >(BUILD_INSTANCE_F32.p());
            BUILD_INSTANCE_F32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectVoid {
    #[inline]
    pub unsafe fn build_object_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_OBJECT_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsObjectBigInt_2::construct::<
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
            CFunctionInfoImplFastApiCallbackOptionsObjectNumber_2::construct::<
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

pub static BUILD_INSTANCE_USIZE_BIGINT: rt::Global<CFunctionInfoImplUsizeCTypeInfoBuilderBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F32: rt::Global<CFunctionInfoImplFastApiCallbackOptionsF32Number_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_U32: rt::Global<
    CFunctionInfoImplF64CTypeInfoBuilder<CTypeInfoBuilderNone<u32, { CTypeInfoFlags::ClampBit as u8 }>>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_BIGINT_BOOL: rt::Global<CFunctionInfoImplFastApiCallbackOptionsValueBool> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_F32_BIGINT: rt::Global<CFunctionInfoImplU32CTypeInfoBuilderObjectBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_BIGINT: rt::Global<CFunctionInfoImplObject<{ Int64Representation::BigInt as u8 }>> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_NUMBER: rt::Global<CFunctionInfoImplFastApiCallbackOptionsU32Bool_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_F32_BIGINT_2: rt::Global<CFunctionInfoImplU32CTypeInfoBuilderF64BigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_I32: rt::Global<CFunctionInfoImplI32CTypeInfoBuilderNone> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_BIGINT_F64: rt::Global<CFunctionInfoImplFastApiCallbackOptionsValueF64> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_F32_NUMBER_2: rt::Global<CFunctionInfoImplU32CTypeInfoBuilderF64Number> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_USIZE: rt::Global<CFunctionInfoImplUsizeCTypeInfoBuilderNumberBool> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_NUMBER: rt::Global<CFunctionInfoImplObject<{ Int64Representation::Number as u8 }>> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS: rt::Global<CFunctionInfoImplI32CTypeInfoBuilderI32Number> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_OBJECT_NUMBER_VOID: rt::Global<CFunctionInfoImplFastApiCallbackOptionsObjectNumber_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_3: rt::Global<CFunctionInfoImplI32CTypeInfoBuilderObjectNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_I32: rt::Global<
    CFunctionInfoImplI32FastApiCallbackOptionsBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_BIGINT: rt::Global<CFunctionInfoImplIsizeCTypeInfoBuilderBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_OBJECT_NUMBER_F64: rt::Global<CFunctionInfoImplFastApiCallbackOptionsObjectNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_F32_NUMBER: rt::Global<CFunctionInfoImplU32CTypeInfoBuilderObjectNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32: rt::Global<CFunctionInfoImplI32CTypeInfoBuilderObjectNumber_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_BIGINT: rt::Global<CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_VOID_NUMBER_VOID: rt::Global<CFunctionInfoImplFastApiCallbackOptionsVoidNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER_F64: rt::Global<CFunctionInfoImplFastApiCallbackOptionsValueF64_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_NUMBER: rt::Global<CFunctionInfoImplIsizeCTypeInfoBuilderNumberIsize> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_I32: rt::Global<
    CFunctionInfoImplF64CTypeInfoBuilder<CTypeInfoBuilderNone<i32, { CTypeInfoFlags::ClampBit as u8 }>>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_OBJECT_BIGINT_VOID: rt::Global<CFunctionInfoImplFastApiCallbackOptionsObjectBigInt_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_U32: rt::Global<CFunctionInfoImplU32CTypeInfoBuilderNone> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_ISIZE: rt::Global<
    CFunctionInfoImplF64CTypeInfoBuilder<CTypeInfoBuilderNone<isize, { CTypeInfoFlags::ClampBit as u8 }>>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_I32: rt::Global<
    CFunctionInfoImplI32FastApiCallbackOptionsNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_VOID: rt::Global<
    CFunctionInfoImplVoidPtrBigIntFastApiCallbackOptions,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VOID_BIGINT_BOOL: rt::Global<CFunctionInfoImplVoidCTypeInfoBuilderBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_BIGINT: rt::Global<CFunctionInfoImplFastApiCallbackOptionsU32Bool> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_FAST_API_CALLBACK_OPTIONS: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsF64Number_2,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VOID_BIGINT_VOID: rt::Global<CFunctionInfoImplFastApiCallbackOptionsVoidBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_NUMBER: rt::Global<
    CFunctionInfoImplU32CTypeInfoBuilderI32<{ Int64Representation::Number as u8 }>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_U32_2: rt::Global<
    CFunctionInfoImplI32CTypeInfoBuilderU32<{ Int64Representation::BigInt as u8 }>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_BIGINT: rt::Global<
    CFunctionInfoImplU32CTypeInfoBuilderI32<{ Int64Representation::BigInt as u8 }>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_OBJECT_BIGINT_F64: rt::Global<CFunctionInfoImplFastApiCallbackOptionsObjectBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT: rt::Global<CFunctionInfoImplObjectCTypeInfoBuilderBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_VOID: rt::Global<
    CFunctionInfoImplVoidPtrNumberFastApiCallbackOptions,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_ISIZE: rt::Global<CFunctionInfoImplIsizeCTypeInfoBuilderNumberBool> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_VOID_NUMBER_BOOL: rt::Global<CFunctionInfoImplVoidCTypeInfoBuilderNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER: rt::Global<CFunctionInfoImplObjectCTypeInfoBuilderNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_NUMBER: rt::Global<CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_2: rt::Global<
    CFunctionInfoImplI32CTypeInfoBuilderI32BigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_USIZE_NUMBER: rt::Global<CFunctionInfoImplUsizeCTypeInfoBuilderNumberUsize> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_U32: rt::Global<
    CFunctionInfoImplI32CTypeInfoBuilderU32<{ Int64Representation::Number as u8 }>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_USIZE: rt::Global<
    CFunctionInfoImplF64CTypeInfoBuilder<CTypeInfoBuilderNone<usize, { CTypeInfoFlags::ClampBit as u8 }>>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER_BOOL: rt::Global<CFunctionInfoImplFastApiCallbackOptionsValueBool_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_2: rt::Global<CFunctionInfoImplI32CTypeInfoBuilderObjectBigInt> =
    rt::Global::zeroed();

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
    ) -> CFunctionBuilderWithFunctionU32CTypeInfoBuilderF64 {
        CFunctionBuilderWithFunctionU32CTypeInfoBuilderF64::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(8, 0b1100000, true),
        ) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_i32_f64_fn(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>,
    ) -> CFunctionBuilderWithFunctionU32CTypeInfoBuilderObject {
        CFunctionBuilderWithFunctionU32CTypeInfoBuilderObject::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(7, 0b1100000, true),
        ) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_i32_fn(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunctionU32CTypeInfoBuilderI32 {
        CFunctionBuilderWithFunctionU32CTypeInfoBuilderI32::new(
            rt::fn_address_with(fn_, rt::Signature::new(6, 0, true)) as *const rt::c_void,
        )
    }

    #[inline]
    pub unsafe fn fn_i32_u32_u32(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunctionI32CTypeInfoBuilderU32 {
        CFunctionBuilderWithFunctionI32CTypeInfoBuilderU32::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(10, 0, false),
        ) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_i32_u32_fast_api_callback_options(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunctionI32CTypeInfoBuilderI32 {
        CFunctionBuilderWithFunctionI32CTypeInfoBuilderI32::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(8, 0, false),
        ) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_i32_fast_api_callback_options(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunctionI32CTypeInfoBuilderObject {
        CFunctionBuilderWithFunctionI32CTypeInfoBuilderObject::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(7, 0, false),
        ) as *const rt::c_void)
    }
}

impl CFunctionArgUnwrap_5 {
    pub unsafe fn make_fn(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: Int64Representation,
    ) -> CFunction {
        if matches!(int64_rep, Int64Representation::Number) {
            return CFunctionBuilderWithFunctionU32CTypeInfoBuilderI32::build_number(&mut CFunctionBuilder::fn_i32_fn(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunctionU32CTypeInfoBuilderI32::build_bigint(&mut CFunctionBuilder::fn_i32_fn(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl CFunctionArgUnwrap_6 {
    pub unsafe fn make_fn_2(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: Int64Representation,
    ) -> CFunction {
        if matches!(int64_rep, Int64Representation::Number) {
            return CFunctionBuilderWithFunctionI32CTypeInfoBuilderU32::build_number(
                &mut CFunctionBuilder::fn_i32_u32_u32(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunctionI32CTypeInfoBuilderU32::build_bigint(&mut CFunctionBuilder::fn_i32_u32_u32(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}
