// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilderWithFunctionBoolBool, CFunctionBuilderWithFunctionBoolVoid_2,
    CFunctionBuilderWithFunctionF32F32, CFunctionBuilderWithFunctionF32Void, CFunctionBuilderWithFunctionF64F64,
    CFunctionBuilderWithFunctionF64Void,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderObject,
    CFunctionBuilderWithFunctionFastOneByteStringBool, CFunctionBuilderWithFunctionFastOneByteStringF32,
    CFunctionBuilderWithFunctionFastOneByteStringF64, CFunctionBuilderWithFunctionFastOneByteStringI32,
    CFunctionBuilderWithFunctionFastOneByteStringIsize, CFunctionBuilderWithFunctionFastOneByteStringU32,
    CFunctionBuilderWithFunctionFastOneByteStringUsize,
    CFunctionBuilderWithFunctionFastOneByteStringVoidCTypeInfoBuilder,
    CFunctionBuilderWithFunctionFastOneByteStringVoidPtrCTypeInfoBuilder, CFunctionBuilderWithFunctionI32I32,
    CFunctionBuilderWithFunctionI32Void, CFunctionBuilderWithFunctionIsizeVoid,
    CFunctionBuilderWithFunctionObjectBoolBool, CFunctionBuilderWithFunctionObjectBoolVoid,
    CFunctionBuilderWithFunctionObjectF32F32, CFunctionBuilderWithFunctionObjectF32Void_2,
    CFunctionBuilderWithFunctionObjectF64F64, CFunctionBuilderWithFunctionObjectF64Void_2,
    CFunctionBuilderWithFunctionObjectI32I32, CFunctionBuilderWithFunctionObjectIsize,
    CFunctionBuilderWithFunctionObjectU32U32, CFunctionBuilderWithFunctionObjectU32Void,
    CFunctionBuilderWithFunctionObjectUsize, CFunctionBuilderWithFunctionObjectValueVoid,
    CFunctionBuilderWithFunctionU32U32, CFunctionBuilderWithFunctionU32Void, CFunctionBuilderWithFunctionUsizeVoid,
    CFunctionBuilderWithFunctionValueObject, CFunctionInfo, CFunctionInfoImplBoolBigInt, CFunctionInfoImplBoolBigInt_2,
    CFunctionInfoImplBoolNumber, CFunctionInfoImplBoolNumber_2, CFunctionInfoImplF32BigIntF32,
    CFunctionInfoImplF32BigIntVoid, CFunctionInfoImplF32NumberF32, CFunctionInfoImplF32NumberVoid,
    CFunctionInfoImplF64BigIntF64, CFunctionInfoImplF64BigIntVoid, CFunctionInfoImplF64NumberF64,
    CFunctionInfoImplF64NumberVoid, CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderBigInt,
    CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderNumber, CFunctionInfoImplFastOneByteStringBoolBigInt,
    CFunctionInfoImplFastOneByteStringBoolNumber, CFunctionInfoImplFastOneByteStringF32BigInt,
    CFunctionInfoImplFastOneByteStringF32Number, CFunctionInfoImplFastOneByteStringF64BigInt,
    CFunctionInfoImplFastOneByteStringF64Number, CFunctionInfoImplFastOneByteStringI32BigInt,
    CFunctionInfoImplFastOneByteStringI32Number, CFunctionInfoImplFastOneByteStringIsizeBigInt,
    CFunctionInfoImplFastOneByteStringIsizeNumber, CFunctionInfoImplFastOneByteStringU32BigInt,
    CFunctionInfoImplFastOneByteStringU32Number, CFunctionInfoImplFastOneByteStringUsizeBigInt,
    CFunctionInfoImplFastOneByteStringUsizeNumber, CFunctionInfoImplFastOneByteStringVoidCTypeInfoBuilderBigInt,
    CFunctionInfoImplFastOneByteStringVoidCTypeInfoBuilderNumber,
    CFunctionInfoImplFastOneByteStringVoidPtrCTypeInfoBuilderBigInt,
    CFunctionInfoImplFastOneByteStringVoidPtrCTypeInfoBuilderNumber, CFunctionInfoImplI32I32BigInt,
    CFunctionInfoImplI32I32Number, CFunctionInfoImplI32VoidBigInt, CFunctionInfoImplI32VoidNumber,
    CFunctionInfoImplIsizeBigIntVoid, CFunctionInfoImplIsizeNumberVoid, CFunctionInfoImplObjectBoolBigInt,
    CFunctionInfoImplObjectBoolBigInt_2, CFunctionInfoImplObjectBoolNumber, CFunctionInfoImplObjectBoolNumber_2,
    CFunctionInfoImplObjectF32BigInt, CFunctionInfoImplObjectF32BigInt_2, CFunctionInfoImplObjectF32Number,
    CFunctionInfoImplObjectF32Number_3, CFunctionInfoImplObjectF64BigInt, CFunctionInfoImplObjectF64BigInt_2,
    CFunctionInfoImplObjectF64Number, CFunctionInfoImplObjectF64Number_3, CFunctionInfoImplObjectI32BigInt,
    CFunctionInfoImplObjectI32Number, CFunctionInfoImplObjectIsizeBigInt, CFunctionInfoImplObjectIsizeNumber,
    CFunctionInfoImplObjectU32U32, CFunctionInfoImplObjectU32U32_2, CFunctionInfoImplObjectU32Void,
    CFunctionInfoImplObjectU32Void_2, CFunctionInfoImplObjectUsizeBigInt, CFunctionInfoImplObjectUsizeNumber,
    CFunctionInfoImplObjectValueVoid, CFunctionInfoImplObjectValueVoid_2, CFunctionInfoImplU32BigIntU32,
    CFunctionInfoImplU32BigIntVoid, CFunctionInfoImplU32NumberU32, CFunctionInfoImplU32NumberVoid,
    CFunctionInfoImplUsizeBigIntVoid, CFunctionInfoImplUsizeNumberVoid, CFunctionInfoImplValueObjectBigInt,
    CFunctionInfoImplValueObjectNumber, TypeInfoHelperBool, TypeInfoHelperF32, TypeInfoHelperF64,
    TypeInfoHelperFastApiCallbackOptions, TypeInfoHelperFastOneByteString, TypeInfoHelperI32, TypeInfoHelperIsize,
    TypeInfoHelperObject, TypeInfoHelperU32, TypeInfoHelperUsize, TypeInfoHelperValue, TypeInfoHelperVoid,
    TypeInfoHelperVoidPtr,
};

impl CFunctionBuilderWithFunctionObjectBoolBool {
    #[inline]
    pub unsafe fn build_bool_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_BIGINT_BOOL_2_GUARD.begin() {
            CFunctionInfoImplObjectBoolBigInt::construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperBool>(
                BUILD_INSTANCE_BOOL_BIGINT_BOOL_2.p(),
            );
            BUILD_INSTANCE_BOOL_BIGINT_BOOL_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_BIGINT_BOOL_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_bool_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_NUMBER_BOOL_GUARD.begin() {
            CFunctionInfoImplObjectBoolNumber::construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperBool>(
                BUILD_INSTANCE_BOOL_NUMBER_BOOL_2.p(),
            );
            BUILD_INSTANCE_BOOL_NUMBER_BOOL_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_NUMBER_BOOL_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionBoolBool {
    #[inline]
    pub unsafe fn build_bool_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_BIGINT_BOOL_GUARD.begin() {
            CFunctionInfoImplBoolBigInt::construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperBool>(
                BUILD_INSTANCE_BOOL_BIGINT_BOOL.p(),
            );
            BUILD_INSTANCE_BOOL_BIGINT_BOOL_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_BIGINT_BOOL.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_bool_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_NUMBER_BOOL_2_GUARD.begin() {
            CFunctionInfoImplBoolNumber::construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperBool>(
                BUILD_INSTANCE_BOOL_NUMBER_BOOL.p(),
            );
            BUILD_INSTANCE_BOOL_NUMBER_BOOL_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_NUMBER_BOOL.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastOneByteStringBool {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_bool_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringBoolBigInt::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_bool_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringBoolNumber::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastOneByteStringF64 {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_f64_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringF64BigInt::construct::<
                TypeInfoHelperF64,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_f64_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringF64Number::construct::<
                TypeInfoHelperF64,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectF64F64 {
    #[inline]
    pub unsafe fn build_f64_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_BIGINT_F64_GUARD.begin() {
            CFunctionInfoImplObjectF64BigInt::construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperF64>(
                BUILD_INSTANCE_F64_BIGINT_F64_2.p(),
            );
            BUILD_INSTANCE_F64_BIGINT_F64_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_BIGINT_F64_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_f64_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_NUMBER_F64_2_GUARD.begin() {
            CFunctionInfoImplObjectF64Number::construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperF64>(
                BUILD_INSTANCE_F64_NUMBER_F64_2.p(),
            );
            BUILD_INSTANCE_F64_NUMBER_F64_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_NUMBER_F64_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionF64F64 {
    #[inline]
    pub unsafe fn build_f64_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_BIGINT_F64_2_GUARD.begin() {
            CFunctionInfoImplF64BigIntF64::construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperF64>(
                BUILD_INSTANCE_F64_BIGINT_F64.p(),
            );
            BUILD_INSTANCE_F64_BIGINT_F64_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_BIGINT_F64.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_f64_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_NUMBER_F64_GUARD.begin() {
            CFunctionInfoImplF64NumberF64::construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperF64>(
                BUILD_INSTANCE_F64_NUMBER_F64.p(),
            );
            BUILD_INSTANCE_F64_NUMBER_F64_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_NUMBER_F64.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastOneByteStringF32 {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_f32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringF32BigInt::construct::<
                TypeInfoHelperF32,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_f32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringF32Number::construct::<
                TypeInfoHelperF32,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectF32F32 {
    #[inline]
    pub unsafe fn build_f32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F32_BIGINT_F32_2_GUARD.begin() {
            CFunctionInfoImplObjectF32BigInt::construct::<TypeInfoHelperF32, TypeInfoHelperObject, TypeInfoHelperF32>(
                BUILD_INSTANCE_F32_BIGINT_F32_2.p(),
            );
            BUILD_INSTANCE_F32_BIGINT_F32_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F32_BIGINT_F32_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_f32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F32_NUMBER_F32_2_GUARD.begin() {
            CFunctionInfoImplObjectF32Number::construct::<TypeInfoHelperF32, TypeInfoHelperObject, TypeInfoHelperF32>(
                BUILD_INSTANCE_F32_NUMBER_F32_2.p(),
            );
            BUILD_INSTANCE_F32_NUMBER_F32_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F32_NUMBER_F32_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionF32F32 {
    #[inline]
    pub unsafe fn build_f32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F32_BIGINT_F32_GUARD.begin() {
            CFunctionInfoImplF32BigIntF32::construct::<TypeInfoHelperF32, TypeInfoHelperObject, TypeInfoHelperF32>(
                BUILD_INSTANCE_F32_BIGINT_F32.p(),
            );
            BUILD_INSTANCE_F32_BIGINT_F32_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F32_BIGINT_F32.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_f32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F32_NUMBER_F32_GUARD.begin() {
            CFunctionInfoImplF32NumberF32::construct::<TypeInfoHelperF32, TypeInfoHelperObject, TypeInfoHelperF32>(
                BUILD_INSTANCE_F32_NUMBER_F32.p(),
            );
            BUILD_INSTANCE_F32_NUMBER_F32_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F32_NUMBER_F32.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastOneByteStringI32 {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_i32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringI32BigInt::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_i32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringI32Number::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectI32I32 {
    #[inline]
    pub unsafe fn build_i32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_BIGINT_I32_2_GUARD.begin() {
            CFunctionInfoImplObjectI32BigInt::construct::<TypeInfoHelperI32, TypeInfoHelperObject, TypeInfoHelperI32>(
                BUILD_INSTANCE_I32_BIGINT_I32_2.p(),
            );
            BUILD_INSTANCE_I32_BIGINT_I32_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_BIGINT_I32_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_i32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_NUMBER_I32_2_GUARD.begin() {
            CFunctionInfoImplObjectI32Number::construct::<TypeInfoHelperI32, TypeInfoHelperObject, TypeInfoHelperI32>(
                BUILD_INSTANCE_I32_NUMBER_I32_2.p(),
            );
            BUILD_INSTANCE_I32_NUMBER_I32_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_NUMBER_I32_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionI32I32 {
    #[inline]
    pub unsafe fn build_i32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_BIGINT_I32_GUARD.begin() {
            CFunctionInfoImplI32I32BigInt::construct::<TypeInfoHelperI32, TypeInfoHelperObject, TypeInfoHelperI32>(
                BUILD_INSTANCE_I32_BIGINT_I32.p(),
            );
            BUILD_INSTANCE_I32_BIGINT_I32_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_BIGINT_I32.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_i32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_NUMBER_I32_GUARD.begin() {
            CFunctionInfoImplI32I32Number::construct::<TypeInfoHelperI32, TypeInfoHelperObject, TypeInfoHelperI32>(
                BUILD_INSTANCE_I32_NUMBER_I32.p(),
            );
            BUILD_INSTANCE_I32_NUMBER_I32_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_NUMBER_I32.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastOneByteStringIsize {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_isize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringIsizeBigInt::construct::<
                TypeInfoHelperIsize,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_isize_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringIsizeNumber::construct::<
                TypeInfoHelperIsize,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastOneByteStringU32 {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_u32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringU32BigInt::construct::<
                TypeInfoHelperU32,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_u32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringU32Number::construct::<
                TypeInfoHelperU32,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectU32U32 {
    #[inline]
    pub unsafe fn build_u32_u32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_BIGINT_U32_2_GUARD.begin() {
            CFunctionInfoImplObjectU32U32::construct::<TypeInfoHelperU32, TypeInfoHelperObject, TypeInfoHelperU32>(
                BUILD_INSTANCE_U32_BIGINT_U32_2.p(),
            );
            BUILD_INSTANCE_U32_BIGINT_U32_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_BIGINT_U32_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_u32_u32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_NUMBER_U32_2_GUARD.begin() {
            CFunctionInfoImplObjectU32U32_2::construct::<TypeInfoHelperU32, TypeInfoHelperObject, TypeInfoHelperU32>(
                BUILD_INSTANCE_U32_NUMBER_U32_2.p(),
            );
            BUILD_INSTANCE_U32_NUMBER_U32_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_NUMBER_U32_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionU32U32 {
    #[inline]
    pub unsafe fn build_u32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_BIGINT_U32_GUARD.begin() {
            CFunctionInfoImplU32BigIntU32::construct::<TypeInfoHelperU32, TypeInfoHelperObject, TypeInfoHelperU32>(
                BUILD_INSTANCE_U32_BIGINT_U32.p(),
            );
            BUILD_INSTANCE_U32_BIGINT_U32_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_BIGINT_U32.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_u32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_NUMBER_U32_GUARD.begin() {
            CFunctionInfoImplU32NumberU32::construct::<TypeInfoHelperU32, TypeInfoHelperObject, TypeInfoHelperU32>(
                BUILD_INSTANCE_U32_NUMBER_U32.p(),
            );
            BUILD_INSTANCE_U32_NUMBER_U32_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_NUMBER_U32.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastOneByteStringUsize {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_usize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringUsizeBigInt::construct::<
                TypeInfoHelperUsize,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_usize_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringUsizeNumber::construct::<
                TypeInfoHelperUsize,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastOneByteStringVoidPtrCTypeInfoBuilder {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_void_ptr_c_type_info_builder_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringVoidPtrCTypeInfoBuilderBigInt::construct::<
                TypeInfoHelperVoidPtr,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_BIGINT.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_void_ptr_c_type_info_builder_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringVoidPtrCTypeInfoBuilderNumber::construct::<
                TypeInfoHelperVoidPtr,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_NUMBER.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectBoolVoid {
    #[inline]
    pub unsafe fn build_bool_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplObjectBoolBigInt_2::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperBool,
            >(BUILD_INSTANCE_BOOL_BIGINT_VOID_2.p());
            BUILD_INSTANCE_BOOL_BIGINT_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_BIGINT_VOID_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_bool_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_NUMBER_VOID_GUARD.begin() {
            CFunctionInfoImplObjectBoolNumber_2::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperBool,
            >(BUILD_INSTANCE_BOOL_NUMBER_VOID_2.p());
            BUILD_INSTANCE_BOOL_NUMBER_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_NUMBER_VOID_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionBoolVoid_2 {
    #[inline]
    pub unsafe fn build_bool_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_BIGINT_VOID_2_GUARD.begin() {
            CFunctionInfoImplBoolBigInt_2::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperBool>(
                BUILD_INSTANCE_BOOL_BIGINT_VOID.p(),
            );
            BUILD_INSTANCE_BOOL_BIGINT_VOID_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_BIGINT_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_bool_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_NUMBER_VOID_2_GUARD.begin() {
            CFunctionInfoImplBoolNumber_2::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperBool>(
                BUILD_INSTANCE_BOOL_NUMBER_VOID.p(),
            );
            BUILD_INSTANCE_BOOL_NUMBER_VOID_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_NUMBER_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastOneByteStringVoidCTypeInfoBuilder {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_void_c_type_info_builder_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringVoidCTypeInfoBuilderBigInt::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_void_c_type_info_builder_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastOneByteStringVoidCTypeInfoBuilderNumber::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperFastOneByteString,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectF64Void_2 {
    #[inline]
    pub unsafe fn build_f64_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplObjectF64BigInt_2::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF64>(
                BUILD_INSTANCE_F64_BIGINT_VOID_2.p(),
            );
            BUILD_INSTANCE_F64_BIGINT_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_BIGINT_VOID_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_f64_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_NUMBER_VOID_GUARD.begin() {
            CFunctionInfoImplObjectF64Number_3::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF64>(
                BUILD_INSTANCE_F64_NUMBER_VOID_2.p(),
            );
            BUILD_INSTANCE_F64_NUMBER_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_NUMBER_VOID_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionF64Void {
    #[inline]
    pub unsafe fn build_f64_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_BIGINT_VOID_2_GUARD.begin() {
            CFunctionInfoImplF64BigIntVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF64>(
                BUILD_INSTANCE_F64_BIGINT_VOID.p(),
            );
            BUILD_INSTANCE_F64_BIGINT_VOID_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_BIGINT_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_f64_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_NUMBER_VOID_2_GUARD.begin() {
            CFunctionInfoImplF64NumberVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF64>(
                BUILD_INSTANCE_F64_NUMBER_VOID.p(),
            );
            BUILD_INSTANCE_F64_NUMBER_VOID_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_NUMBER_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectF32Void_2 {
    #[inline]
    pub unsafe fn build_f32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F32_BIGINT_VOID_2_GUARD.begin() {
            CFunctionInfoImplObjectF32BigInt_2::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF32>(
                BUILD_INSTANCE_F32_BIGINT_VOID_2.p(),
            );
            BUILD_INSTANCE_F32_BIGINT_VOID_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F32_BIGINT_VOID_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_f32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F32_NUMBER_VOID_2_GUARD.begin() {
            CFunctionInfoImplObjectF32Number_3::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF32>(
                BUILD_INSTANCE_F32_NUMBER_VOID_2.p(),
            );
            BUILD_INSTANCE_F32_NUMBER_VOID_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F32_NUMBER_VOID_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionF32Void {
    #[inline]
    pub unsafe fn build_f32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F32_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplF32BigIntVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF32>(
                BUILD_INSTANCE_F32_BIGINT_VOID.p(),
            );
            BUILD_INSTANCE_F32_BIGINT_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F32_BIGINT_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_f32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F32_NUMBER_VOID_GUARD.begin() {
            CFunctionInfoImplF32NumberVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF32>(
                BUILD_INSTANCE_F32_NUMBER_VOID.p(),
            );
            BUILD_INSTANCE_F32_NUMBER_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F32_NUMBER_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionI32Void {
    #[inline]
    pub unsafe fn build_i32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplI32VoidBigInt::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperI32>(
                BUILD_INSTANCE_I32_BIGINT_VOID.p(),
            );
            BUILD_INSTANCE_I32_BIGINT_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_BIGINT_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_i32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_NUMBER_VOID_GUARD.begin() {
            CFunctionInfoImplI32VoidNumber::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperI32>(
                BUILD_INSTANCE_I32_NUMBER_VOID.p(),
            );
            BUILD_INSTANCE_I32_NUMBER_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_NUMBER_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectIsize {
    #[inline]
    pub unsafe fn build_isize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            CFunctionInfoImplObjectIsizeBigInt::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperIsize,
            >(BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS.p());
            BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_isize_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            CFunctionInfoImplObjectIsizeNumber::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperIsize,
            >(BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS.p());
            BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionIsizeVoid {
    #[inline]
    pub unsafe fn build_isize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_ISIZE_BIGINT_GUARD.begin() {
            CFunctionInfoImplIsizeBigIntVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperIsize>(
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
            CFunctionInfoImplIsizeNumberVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperIsize>(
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

impl CFunctionBuilderWithFunctionObjectU32Void {
    #[inline]
    pub unsafe fn build_u32_void_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_BIGINT_VOID_2_GUARD.begin() {
            CFunctionInfoImplObjectU32Void::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperU32>(
                BUILD_INSTANCE_U32_BIGINT_VOID_2.p(),
            );
            BUILD_INSTANCE_U32_BIGINT_VOID_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_BIGINT_VOID_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_u32_void_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_NUMBER_VOID_GUARD.begin() {
            CFunctionInfoImplObjectU32Void_2::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperU32>(
                BUILD_INSTANCE_U32_NUMBER_VOID_2.p(),
            );
            BUILD_INSTANCE_U32_NUMBER_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_NUMBER_VOID_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionU32Void {
    #[inline]
    pub unsafe fn build_u32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplU32BigIntVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperU32>(
                BUILD_INSTANCE_U32_BIGINT_VOID.p(),
            );
            BUILD_INSTANCE_U32_BIGINT_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_BIGINT_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_u32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_NUMBER_VOID_2_GUARD.begin() {
            CFunctionInfoImplU32NumberVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperU32>(
                BUILD_INSTANCE_U32_NUMBER_VOID.p(),
            );
            BUILD_INSTANCE_U32_NUMBER_VOID_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_NUMBER_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectUsize {
    #[inline]
    pub unsafe fn build_usize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            CFunctionInfoImplObjectUsizeBigInt::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperUsize,
            >(BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS.p());
            BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_usize_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            CFunctionInfoImplObjectUsizeNumber::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperUsize,
            >(BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS.p());
            BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionUsizeVoid {
    #[inline]
    pub unsafe fn build_usize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_USIZE_BIGINT_GUARD.begin() {
            CFunctionInfoImplUsizeBigIntVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperUsize>(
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
            CFunctionInfoImplUsizeNumberVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperUsize>(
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

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderObject {
    #[inline]
    pub unsafe fn build_fast_api_callback_options_void_c_type_info_builder_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderBigInt::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperFastApiCallbackOptions,
            >(BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT.p());
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_api_callback_options_void_c_type_info_builder_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderNumber::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperFastApiCallbackOptions,
            >(BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER.p());
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectValueVoid {
    #[inline]
    pub unsafe fn build_value_void_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            CFunctionInfoImplObjectValueVoid::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperValue>(
                BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS.p(),
            );
            BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_value_void_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            CFunctionInfoImplObjectValueVoid_2::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperValue,
            >(BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS.p());
            BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionValueObject {
    #[inline]
    pub unsafe fn build_value_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_BIGINT_GUARD.begin() {
            CFunctionInfoImplValueObjectBigInt::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperValue,
            >(BUILD_INSTANCE_VALUE_BIGINT.p());
            BUILD_INSTANCE_VALUE_BIGINT_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VALUE_BIGINT.p() as *const CFunctionInfo));
            *v
        }
    }

    #[inline]
    pub unsafe fn build_value_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_NUMBER_GUARD.begin() {
            CFunctionInfoImplValueObjectNumber::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperValue,
            >(BUILD_INSTANCE_VALUE_NUMBER.p());
            BUILD_INSTANCE_VALUE_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VALUE_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

pub static BUILD_INSTANCE_VALUE_BIGINT: rt::Global<CFunctionInfoImplValueObjectBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS: rt::Global<CFunctionInfoImplObjectIsizeNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS: rt::Global<CFunctionInfoImplObjectUsizeNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER: rt::Global<CFunctionInfoImplFastOneByteStringU32Number> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER: rt::Global<CFunctionInfoImplFastOneByteStringF64Number> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_NUMBER_VOID_2: rt::Global<CFunctionInfoImplObjectF32Number_3> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_BIGINT_VOID: rt::Global<CFunctionInfoImplF32BigIntVoid> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER: rt::Global<CFunctionInfoImplFastOneByteStringUsizeNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT: rt::Global<CFunctionInfoImplFastOneByteStringI32BigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_NUMBER_VOID: rt::Global<CFunctionInfoImplBoolNumber_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_BIGINT_VOID: rt::Global<CFunctionInfoImplU32BigIntVoid> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_BIGINT_BOOL: rt::Global<CFunctionInfoImplBoolBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_NUMBER_VOID: rt::Global<CFunctionInfoImplI32VoidNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_NUMBER_F64_2: rt::Global<CFunctionInfoImplObjectF64Number> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_BIGINT_VOID: rt::Global<CFunctionInfoImplF64BigIntVoid> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_BIGINT_U32_2: rt::Global<CFunctionInfoImplObjectU32U32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER: rt::Global<CFunctionInfoImplFastOneByteStringI32Number> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER: rt::Global<CFunctionInfoImplValueObjectNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_BIGINT_VOID: rt::Global<CFunctionInfoImplBoolBigInt_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_BIGINT_U32: rt::Global<CFunctionInfoImplU32BigIntU32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_NUMBER_BOOL_2: rt::Global<CFunctionInfoImplObjectBoolNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS: rt::Global<CFunctionInfoImplObjectUsizeBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_NUMBER_I32_2: rt::Global<CFunctionInfoImplObjectI32Number> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_NUMBER_U32: rt::Global<CFunctionInfoImplU32NumberU32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER: rt::Global<CFunctionInfoImplFastOneByteStringIsizeNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_USIZE_BIGINT: rt::Global<CFunctionInfoImplUsizeBigIntVoid> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_BIGINT_I32_2: rt::Global<CFunctionInfoImplObjectI32BigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_BIGINT_F64: rt::Global<CFunctionInfoImplF64BigIntF64> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER: rt::Global<CFunctionInfoImplFastOneByteStringBoolNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT: rt::Global<CFunctionInfoImplFastOneByteStringBoolBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_NUMBER_VOID: rt::Global<CFunctionInfoImplF32NumberVoid> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT: rt::Global<CFunctionInfoImplFastOneByteStringF64BigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_NUMBER: rt::Global<CFunctionInfoImplIsizeNumberVoid> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_NUMBER_VOID_2: rt::Global<CFunctionInfoImplObjectBoolNumber_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_BIGINT_I32: rt::Global<CFunctionInfoImplI32I32BigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_USIZE_NUMBER: rt::Global<CFunctionInfoImplUsizeNumberVoid> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_NUMBER_VOID: rt::Global<CFunctionInfoImplF64NumberVoid> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_NUMBER_VOID: rt::Global<CFunctionInfoImplU32NumberVoid> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_NUMBER_BOOL: rt::Global<CFunctionInfoImplBoolNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_BIGINT_VOID_2: rt::Global<CFunctionInfoImplObjectU32Void> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT: rt::Global<
    CFunctionInfoImplFastOneByteStringVoidCTypeInfoBuilderBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_NUMBER_U32_2: rt::Global<CFunctionInfoImplObjectU32U32_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER: rt::Global<CFunctionInfoImplFastOneByteStringF32Number> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_BIGINT_F64_2: rt::Global<CFunctionInfoImplObjectF64BigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_BIGINT: rt::Global<
    CFunctionInfoImplFastOneByteStringVoidPtrCTypeInfoBuilderBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_BIGINT_F32: rt::Global<CFunctionInfoImplF32BigIntF32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS: rt::Global<CFunctionInfoImplObjectValueVoid> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS: rt::Global<CFunctionInfoImplObjectIsizeBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_BIGINT_VOID_2: rt::Global<CFunctionInfoImplObjectBoolBigInt_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_BIGINT_F32_2: rt::Global<CFunctionInfoImplObjectF32BigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER: rt::Global<
    CFunctionInfoImplFastOneByteStringVoidCTypeInfoBuilderNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT: rt::Global<CFunctionInfoImplFastOneByteStringF32BigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_BIGINT_VOID: rt::Global<CFunctionInfoImplI32VoidBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_NUMBER_VOID_2: rt::Global<CFunctionInfoImplObjectF64Number_3> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_NUMBER_I32: rt::Global<CFunctionInfoImplI32I32Number> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT: rt::Global<CFunctionInfoImplFastOneByteStringIsizeBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_BIGINT_BOOL_2: rt::Global<CFunctionInfoImplObjectBoolBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT: rt::Global<CFunctionInfoImplFastOneByteStringU32BigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_NUMBER_F32: rt::Global<CFunctionInfoImplF32NumberF32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_NUMBER_VOID_2: rt::Global<CFunctionInfoImplObjectU32Void_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_NUMBER_F64: rt::Global<CFunctionInfoImplF64NumberF64> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_BIGINT_VOID_2: rt::Global<CFunctionInfoImplObjectF32BigInt_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS: rt::Global<CFunctionInfoImplObjectValueVoid_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT: rt::Global<CFunctionInfoImplFastOneByteStringUsizeBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_BIGINT: rt::Global<CFunctionInfoImplIsizeBigIntVoid> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_BIGINT_VOID_2: rt::Global<CFunctionInfoImplObjectF64BigInt_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_NUMBER_F32_2: rt::Global<CFunctionInfoImplObjectF32Number> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_NUMBER: rt::Global<
    CFunctionInfoImplFastOneByteStringVoidPtrCTypeInfoBuilderNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_BIGINT_F64_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_NUMBER_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_NUMBER_F32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_BIGINT_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_BIGINT_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_BIGINT_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_NUMBER_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_NUMBER_I32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_ISIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_USIZE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_BIGINT_VOID_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_BIGINT_BOOL_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_BIGINT_VOID_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_NUMBER_VOID_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_NUMBER_F64_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_BIGINT_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_NUMBER_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_NUMBER_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_NUMBER_VOID_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_NUMBER_BOOL_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_USIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_NUMBER_U32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_NUMBER_I32_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_BIGINT_F32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_BIGINT_I32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_BIGINT_I32_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_NUMBER_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_BIGINT_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_BIGINT_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_NUMBER_F64_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_BIGINT_VOID_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_NUMBER_BOOL_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_BIGINT_F32_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_BIGINT_VOID_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_ISIZE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_NUMBER_F32_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_BIGINT_BOOL_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_NUMBER_VOID_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_NUMBER_VOID_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_C_TYPE_INFO_BUILDER_NUMBER_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_NUMBER_U32_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_BIGINT_F64_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_BIGINT_U32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_BIGINT_U32_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();
