// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilderWithFunctionBoolBool, CFunctionBuilderWithFunctionBoolFastOneByteString,
    CFunctionBuilderWithFunctionF32F32, CFunctionBuilderWithFunctionF32FastOneByteString,
    CFunctionBuilderWithFunctionF64F64, CFunctionBuilderWithFunctionF64FastOneByteString,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolBool,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolVoid,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsF32F32,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void_2,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsF64F64,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void_2,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsI32I32, CFunctionBuilderWithFunctionFastApiCallbackOptionsIsize,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsU32U32,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Void, CFunctionBuilderWithFunctionFastApiCallbackOptionsUsize,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsValueVoid, CFunctionBuilderWithFunctionI32FastOneByteString,
    CFunctionBuilderWithFunctionI32I32, CFunctionBuilderWithFunctionIsize,
    CFunctionBuilderWithFunctionU32FastOneByteString, CFunctionBuilderWithFunctionU32U32,
    CFunctionBuilderWithFunctionUsize, CFunctionBuilderWithFunctionVoidBool, CFunctionBuilderWithFunctionVoidF32,
    CFunctionBuilderWithFunctionVoidF64, CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsObject,
    CFunctionBuilderWithFunctionVoidFastOneByteString, CFunctionBuilderWithFunctionVoidI32,
    CFunctionBuilderWithFunctionVoidIsize, CFunctionBuilderWithFunctionVoidPtrFastOneByteString,
    CFunctionBuilderWithFunctionVoidU32, CFunctionBuilderWithFunctionVoidUsize, CFunctionBuilderWithFunctionVoidValue,
    CFunctionInfoImplBoolBigIntBool, CFunctionInfoImplBoolBigIntFastOneByteString, CFunctionInfoImplBoolNumberBool,
    CFunctionInfoImplBoolNumberFastOneByteString, CFunctionInfoImplF32BigIntF32,
    CFunctionInfoImplF32BigIntFastOneByteString, CFunctionInfoImplF32NumberF32,
    CFunctionInfoImplF32NumberFastOneByteString, CFunctionInfoImplF64BigIntF64,
    CFunctionInfoImplF64BigIntFastOneByteString, CFunctionInfoImplF64NumberF64,
    CFunctionInfoImplF64NumberFastOneByteString, CFunctionInfoImplFastApiCallbackOptionsBoolBigInt,
    CFunctionInfoImplFastApiCallbackOptionsBoolBigInt_2, CFunctionInfoImplFastApiCallbackOptionsBoolNumber,
    CFunctionInfoImplFastApiCallbackOptionsBoolNumber_2, CFunctionInfoImplFastApiCallbackOptionsF32BigInt,
    CFunctionInfoImplFastApiCallbackOptionsF32BigInt_2, CFunctionInfoImplFastApiCallbackOptionsF32Number,
    CFunctionInfoImplFastApiCallbackOptionsF32Number_3, CFunctionInfoImplFastApiCallbackOptionsF64BigInt,
    CFunctionInfoImplFastApiCallbackOptionsF64BigInt_2, CFunctionInfoImplFastApiCallbackOptionsF64Number,
    CFunctionInfoImplFastApiCallbackOptionsF64Number_3, CFunctionInfoImplFastApiCallbackOptionsI32BigInt,
    CFunctionInfoImplFastApiCallbackOptionsI32Number, CFunctionInfoImplFastApiCallbackOptionsIsizeBigInt,
    CFunctionInfoImplFastApiCallbackOptionsIsizeNumber, CFunctionInfoImplFastApiCallbackOptionsU32U32,
    CFunctionInfoImplFastApiCallbackOptionsU32U32_2, CFunctionInfoImplFastApiCallbackOptionsU32Void,
    CFunctionInfoImplFastApiCallbackOptionsU32Void_2, CFunctionInfoImplFastApiCallbackOptionsUsizeBigInt,
    CFunctionInfoImplFastApiCallbackOptionsUsizeNumber, CFunctionInfoImplFastApiCallbackOptionsValueVoid,
    CFunctionInfoImplFastApiCallbackOptionsValueVoid_2, CFunctionInfoImplI32FastOneByteStringBigInt,
    CFunctionInfoImplI32FastOneByteStringNumber, CFunctionInfoImplI32I32BigInt, CFunctionInfoImplI32I32Number,
    CFunctionInfoImplIsizeBigInt, CFunctionInfoImplIsizeNumber, CFunctionInfoImplU32BigIntFastOneByteString,
    CFunctionInfoImplU32BigIntU32, CFunctionInfoImplU32NumberFastOneByteString, CFunctionInfoImplU32NumberU32,
    CFunctionInfoImplUsizeBigInt, CFunctionInfoImplUsizeNumber, CFunctionInfoImplVoidBoolBigInt,
    CFunctionInfoImplVoidBoolNumber, CFunctionInfoImplVoidF32BigInt, CFunctionInfoImplVoidF32Number,
    CFunctionInfoImplVoidF64BigInt, CFunctionInfoImplVoidF64Number, CFunctionInfoImplVoidFastApiCallbackOptionsBigInt,
    CFunctionInfoImplVoidFastApiCallbackOptionsNumber, CFunctionInfoImplVoidFastOneByteStringBigInt,
    CFunctionInfoImplVoidFastOneByteStringNumber, CFunctionInfoImplVoidI32BigInt, CFunctionInfoImplVoidI32Number,
    CFunctionInfoImplVoidIsizeBigInt, CFunctionInfoImplVoidIsizeNumber,
    CFunctionInfoImplVoidPtrBigIntFastOneByteString, CFunctionInfoImplVoidPtrNumberFastOneByteString,
    CFunctionInfoImplVoidU32BigInt, CFunctionInfoImplVoidU32Number, CFunctionInfoImplVoidUsizeBigInt,
    CFunctionInfoImplVoidUsizeNumber, CFunctionInfoImplVoidValueBigInt, CFunctionInfoImplVoidValueNumber,
    TypeInfoHelperBool, TypeInfoHelperF32, TypeInfoHelperF64, TypeInfoHelperFastApiCallbackOptions,
    TypeInfoHelperFastOneByteString, TypeInfoHelperI32, TypeInfoHelperIsize, TypeInfoHelperObject, TypeInfoHelperU32,
    TypeInfoHelperUsize, TypeInfoHelperValue, TypeInfoHelperVoid, TypeInfoHelperVoidPtr,
};
use rt::{Place as _, Ptr, Text as _};

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolBool {
    #[inline]
    pub unsafe fn build_bool_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_BOOL_BIGINT_BOOL_2_GUARD.begin() {
            BUILD_INSTANCE_BOOL_BIGINT_BOOL_2
                .p()
                .construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperBool>();
            BUILD_INSTANCE_BOOL_BIGINT_BOOL_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_BOOL_BIGINT_BOOL_2.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_bool_number(&self) -> CFunction {
        if BUILD_INSTANCE_BOOL_NUMBER_BOOL_GUARD.begin() {
            BUILD_INSTANCE_BOOL_NUMBER_BOOL_2
                .p()
                .construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperBool>();
            BUILD_INSTANCE_BOOL_NUMBER_BOOL_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_BOOL_NUMBER_BOOL_2.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionBoolBool {
    #[inline]
    pub unsafe fn build_bool_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_BOOL_BIGINT_BOOL_GUARD.begin() {
            BUILD_INSTANCE_BOOL_BIGINT_BOOL
                .p()
                .construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperBool>();
            BUILD_INSTANCE_BOOL_BIGINT_BOOL_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_BOOL_BIGINT_BOOL.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_bool_number(&self) -> CFunction {
        if BUILD_INSTANCE_BOOL_NUMBER_BOOL_2_GUARD.begin() {
            BUILD_INSTANCE_BOOL_NUMBER_BOOL
                .p()
                .construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperBool>();
            BUILD_INSTANCE_BOOL_NUMBER_BOOL_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_BOOL_NUMBER_BOOL.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionBoolFastOneByteString {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_bool_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT
                .p()
                .construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_bool_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER
                .p()
                .construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionF64FastOneByteString {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_f64_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT
                .p()
                .construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_f64_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER
                .p()
                .construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsF64F64 {
    #[inline]
    pub unsafe fn build_f64_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_F64_BIGINT_F64_GUARD.begin() {
            BUILD_INSTANCE_F64_BIGINT_F64_2
                .p()
                .construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperF64>();
            BUILD_INSTANCE_F64_BIGINT_F64_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F64_BIGINT_F64_2.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_f64_number(&self) -> CFunction {
        if BUILD_INSTANCE_F64_NUMBER_F64_2_GUARD.begin() {
            BUILD_INSTANCE_F64_NUMBER_F64_2
                .p()
                .construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperF64>();
            BUILD_INSTANCE_F64_NUMBER_F64_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F64_NUMBER_F64_2.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionF64F64 {
    #[inline]
    pub unsafe fn build_f64_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_F64_BIGINT_F64_2_GUARD.begin() {
            BUILD_INSTANCE_F64_BIGINT_F64.p().construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperF64>();
            BUILD_INSTANCE_F64_BIGINT_F64_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F64_BIGINT_F64.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_f64_number(&self) -> CFunction {
        if BUILD_INSTANCE_F64_NUMBER_F64_GUARD.begin() {
            BUILD_INSTANCE_F64_NUMBER_F64.p().construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperF64>();
            BUILD_INSTANCE_F64_NUMBER_F64_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F64_NUMBER_F64.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionF32FastOneByteString {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_f32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT
                .p()
                .construct::<TypeInfoHelperF32, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_f32_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER
                .p()
                .construct::<TypeInfoHelperF32, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsF32F32 {
    #[inline]
    pub unsafe fn build_f32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_F32_BIGINT_F32_2_GUARD.begin() {
            BUILD_INSTANCE_F32_BIGINT_F32_2
                .p()
                .construct::<TypeInfoHelperF32, TypeInfoHelperObject, TypeInfoHelperF32>();
            BUILD_INSTANCE_F32_BIGINT_F32_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F32_BIGINT_F32_2.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_f32_number(&self) -> CFunction {
        if BUILD_INSTANCE_F32_NUMBER_F32_2_GUARD.begin() {
            BUILD_INSTANCE_F32_NUMBER_F32_2
                .p()
                .construct::<TypeInfoHelperF32, TypeInfoHelperObject, TypeInfoHelperF32>();
            BUILD_INSTANCE_F32_NUMBER_F32_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F32_NUMBER_F32_2.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionF32F32 {
    #[inline]
    pub unsafe fn build_f32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_F32_BIGINT_F32_GUARD.begin() {
            BUILD_INSTANCE_F32_BIGINT_F32.p().construct::<TypeInfoHelperF32, TypeInfoHelperObject, TypeInfoHelperF32>();
            BUILD_INSTANCE_F32_BIGINT_F32_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F32_BIGINT_F32.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_f32_number(&self) -> CFunction {
        if BUILD_INSTANCE_F32_NUMBER_F32_GUARD.begin() {
            BUILD_INSTANCE_F32_NUMBER_F32.p().construct::<TypeInfoHelperF32, TypeInfoHelperObject, TypeInfoHelperF32>();
            BUILD_INSTANCE_F32_NUMBER_F32_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F32_NUMBER_F32.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionI32FastOneByteString {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_i32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT
                .p()
                .construct::<TypeInfoHelperI32, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_i32_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER
                .p()
                .construct::<TypeInfoHelperI32, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsI32I32 {
    #[inline]
    pub unsafe fn build_i32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_I32_BIGINT_I32_2_GUARD.begin() {
            BUILD_INSTANCE_I32_BIGINT_I32_2
                .p()
                .construct::<TypeInfoHelperI32, TypeInfoHelperObject, TypeInfoHelperI32>();
            BUILD_INSTANCE_I32_BIGINT_I32_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_I32_BIGINT_I32_2.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_i32_number(&self) -> CFunction {
        if BUILD_INSTANCE_I32_NUMBER_I32_2_GUARD.begin() {
            BUILD_INSTANCE_I32_NUMBER_I32_2
                .p()
                .construct::<TypeInfoHelperI32, TypeInfoHelperObject, TypeInfoHelperI32>();
            BUILD_INSTANCE_I32_NUMBER_I32_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_I32_NUMBER_I32_2.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionI32I32 {
    #[inline]
    pub unsafe fn build_i32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_I32_BIGINT_I32_GUARD.begin() {
            BUILD_INSTANCE_I32_BIGINT_I32.p().construct::<TypeInfoHelperI32, TypeInfoHelperObject, TypeInfoHelperI32>();
            BUILD_INSTANCE_I32_BIGINT_I32_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_I32_BIGINT_I32.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_i32_number(&self) -> CFunction {
        if BUILD_INSTANCE_I32_NUMBER_I32_GUARD.begin() {
            BUILD_INSTANCE_I32_NUMBER_I32.p().construct::<TypeInfoHelperI32, TypeInfoHelperObject, TypeInfoHelperI32>();
            BUILD_INSTANCE_I32_NUMBER_I32_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_I32_NUMBER_I32.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionIsize {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_isize_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT
                .p()
                .construct::<TypeInfoHelperIsize, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_isize_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER
                .p()
                .construct::<TypeInfoHelperIsize, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionU32FastOneByteString {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_u32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT
                .p()
                .construct::<TypeInfoHelperU32, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_u32_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER
                .p()
                .construct::<TypeInfoHelperU32, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsU32U32 {
    #[inline]
    pub unsafe fn build_u32_u32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_U32_BIGINT_U32_2_GUARD.begin() {
            BUILD_INSTANCE_U32_BIGINT_U32_2
                .p()
                .construct::<TypeInfoHelperU32, TypeInfoHelperObject, TypeInfoHelperU32>();
            BUILD_INSTANCE_U32_BIGINT_U32_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_U32_BIGINT_U32_2.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_u32_u32_number(&self) -> CFunction {
        if BUILD_INSTANCE_U32_NUMBER_U32_2_GUARD.begin() {
            BUILD_INSTANCE_U32_NUMBER_U32_2
                .p()
                .construct::<TypeInfoHelperU32, TypeInfoHelperObject, TypeInfoHelperU32>();
            BUILD_INSTANCE_U32_NUMBER_U32_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_U32_NUMBER_U32_2.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionU32U32 {
    #[inline]
    pub unsafe fn build_u32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_U32_BIGINT_U32_GUARD.begin() {
            BUILD_INSTANCE_U32_BIGINT_U32.p().construct::<TypeInfoHelperU32, TypeInfoHelperObject, TypeInfoHelperU32>();
            BUILD_INSTANCE_U32_BIGINT_U32_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_U32_BIGINT_U32.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_u32_number(&self) -> CFunction {
        if BUILD_INSTANCE_U32_NUMBER_U32_GUARD.begin() {
            BUILD_INSTANCE_U32_NUMBER_U32.p().construct::<TypeInfoHelperU32, TypeInfoHelperObject, TypeInfoHelperU32>();
            BUILD_INSTANCE_U32_NUMBER_U32_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_U32_NUMBER_U32.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionUsize {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_usize_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT
                .p()
                .construct::<TypeInfoHelperUsize, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_usize_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER
                .p()
                .construct::<TypeInfoHelperUsize, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidPtrFastOneByteString {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_void_ptr_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_BIGINT
                .p()
                .construct::<TypeInfoHelperVoidPtr, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_void_ptr_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_NUMBER
                .p()
                .construct::<TypeInfoHelperVoidPtr, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolVoid {
    #[inline]
    pub unsafe fn build_bool_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_BOOL_BIGINT_VOID_GUARD.begin() {
            BUILD_INSTANCE_BOOL_BIGINT_VOID_2
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperBool>();
            BUILD_INSTANCE_BOOL_BIGINT_VOID_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_BOOL_BIGINT_VOID_2.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_bool_number(&self) -> CFunction {
        if BUILD_INSTANCE_BOOL_NUMBER_VOID_GUARD.begin() {
            BUILD_INSTANCE_BOOL_NUMBER_VOID_2
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperBool>();
            BUILD_INSTANCE_BOOL_NUMBER_VOID_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_BOOL_NUMBER_VOID_2.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidBool {
    #[inline]
    pub unsafe fn build_bool_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_BOOL_BIGINT_VOID_2_GUARD.begin() {
            BUILD_INSTANCE_BOOL_BIGINT_VOID
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperBool>();
            BUILD_INSTANCE_BOOL_BIGINT_VOID_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_BOOL_BIGINT_VOID.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_bool_number(&self) -> CFunction {
        if BUILD_INSTANCE_BOOL_NUMBER_VOID_2_GUARD.begin() {
            BUILD_INSTANCE_BOOL_NUMBER_VOID
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperBool>();
            BUILD_INSTANCE_BOOL_NUMBER_VOID_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_BOOL_NUMBER_VOID.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidFastOneByteString {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_void_c_type_info_builder_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT_GUARD.end();
        }
        rt::local!(
            v = CFunction::construct(
                self.fn_,
                BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT.p().cast()
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_void_c_type_info_builder_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER_GUARD.end();
        }
        rt::local!(
            v = CFunction::construct(
                self.fn_,
                BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER.p().cast()
            )
        );
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void_2 {
    #[inline]
    pub unsafe fn build_f64_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_F64_BIGINT_VOID_GUARD.begin() {
            BUILD_INSTANCE_F64_BIGINT_VOID_2
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF64>();
            BUILD_INSTANCE_F64_BIGINT_VOID_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F64_BIGINT_VOID_2.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_f64_number(&self) -> CFunction {
        if BUILD_INSTANCE_F64_NUMBER_VOID_GUARD.begin() {
            BUILD_INSTANCE_F64_NUMBER_VOID_2
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF64>();
            BUILD_INSTANCE_F64_NUMBER_VOID_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F64_NUMBER_VOID_2.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidF64 {
    #[inline]
    pub unsafe fn build_f64_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_F64_BIGINT_VOID_2_GUARD.begin() {
            BUILD_INSTANCE_F64_BIGINT_VOID
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF64>();
            BUILD_INSTANCE_F64_BIGINT_VOID_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F64_BIGINT_VOID.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_f64_number(&self) -> CFunction {
        if BUILD_INSTANCE_F64_NUMBER_VOID_2_GUARD.begin() {
            BUILD_INSTANCE_F64_NUMBER_VOID
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF64>();
            BUILD_INSTANCE_F64_NUMBER_VOID_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F64_NUMBER_VOID.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void_2 {
    #[inline]
    pub unsafe fn build_f32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_F32_BIGINT_VOID_2_GUARD.begin() {
            BUILD_INSTANCE_F32_BIGINT_VOID_2
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF32>();
            BUILD_INSTANCE_F32_BIGINT_VOID_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F32_BIGINT_VOID_2.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_f32_number(&self) -> CFunction {
        if BUILD_INSTANCE_F32_NUMBER_VOID_2_GUARD.begin() {
            BUILD_INSTANCE_F32_NUMBER_VOID_2
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF32>();
            BUILD_INSTANCE_F32_NUMBER_VOID_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F32_NUMBER_VOID_2.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidF32 {
    #[inline]
    pub unsafe fn build_f32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_F32_BIGINT_VOID_GUARD.begin() {
            BUILD_INSTANCE_F32_BIGINT_VOID
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF32>();
            BUILD_INSTANCE_F32_BIGINT_VOID_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F32_BIGINT_VOID.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_f32_number(&self) -> CFunction {
        if BUILD_INSTANCE_F32_NUMBER_VOID_GUARD.begin() {
            BUILD_INSTANCE_F32_NUMBER_VOID
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF32>();
            BUILD_INSTANCE_F32_NUMBER_VOID_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_F32_NUMBER_VOID.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidI32 {
    #[inline]
    pub unsafe fn build_i32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_I32_BIGINT_VOID_GUARD.begin() {
            BUILD_INSTANCE_I32_BIGINT_VOID
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperI32>();
            BUILD_INSTANCE_I32_BIGINT_VOID_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_I32_BIGINT_VOID.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_i32_number(&self) -> CFunction {
        if BUILD_INSTANCE_I32_NUMBER_VOID_GUARD.begin() {
            BUILD_INSTANCE_I32_NUMBER_VOID
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperI32>();
            BUILD_INSTANCE_I32_NUMBER_VOID_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_I32_NUMBER_VOID.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsIsize {
    #[inline]
    pub unsafe fn build_isize_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperIsize>();
            BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        rt::local!(
            v = CFunction::construct(self.fn_, BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS.p().cast())
        );
        *v
    }

    #[inline]
    pub unsafe fn build_isize_number(&self) -> CFunction {
        if BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperIsize>();
            BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        rt::local!(
            v = CFunction::construct(self.fn_, BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS.p().cast())
        );
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidIsize {
    #[inline]
    pub unsafe fn build_isize_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_ISIZE_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_ISIZE_BIGINT
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperIsize>();
            BUILD_INSTANCE_ISIZE_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_ISIZE_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_isize_number(&self) -> CFunction {
        if BUILD_INSTANCE_ISIZE_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_ISIZE_NUMBER
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperIsize>();
            BUILD_INSTANCE_ISIZE_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_ISIZE_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Void {
    #[inline]
    pub unsafe fn build_u32_void_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_U32_BIGINT_VOID_2_GUARD.begin() {
            BUILD_INSTANCE_U32_BIGINT_VOID_2
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperU32>();
            BUILD_INSTANCE_U32_BIGINT_VOID_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_U32_BIGINT_VOID_2.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_u32_void_number(&self) -> CFunction {
        if BUILD_INSTANCE_U32_NUMBER_VOID_GUARD.begin() {
            BUILD_INSTANCE_U32_NUMBER_VOID_2
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperU32>();
            BUILD_INSTANCE_U32_NUMBER_VOID_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_U32_NUMBER_VOID_2.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidU32 {
    #[inline]
    pub unsafe fn build_u32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_U32_BIGINT_VOID_GUARD.begin() {
            BUILD_INSTANCE_U32_BIGINT_VOID
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperU32>();
            BUILD_INSTANCE_U32_BIGINT_VOID_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_U32_BIGINT_VOID.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_u32_number(&self) -> CFunction {
        if BUILD_INSTANCE_U32_NUMBER_VOID_2_GUARD.begin() {
            BUILD_INSTANCE_U32_NUMBER_VOID
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperU32>();
            BUILD_INSTANCE_U32_NUMBER_VOID_2_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_U32_NUMBER_VOID.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsUsize {
    #[inline]
    pub unsafe fn build_usize_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperUsize>();
            BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        rt::local!(
            v = CFunction::construct(self.fn_, BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS.p().cast())
        );
        *v
    }

    #[inline]
    pub unsafe fn build_usize_number(&self) -> CFunction {
        if BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperUsize>();
            BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        rt::local!(
            v = CFunction::construct(self.fn_, BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS.p().cast())
        );
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidUsize {
    #[inline]
    pub unsafe fn build_usize_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_USIZE_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_USIZE_BIGINT
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperUsize>();
            BUILD_INSTANCE_USIZE_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_USIZE_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_usize_number(&self) -> CFunction {
        if BUILD_INSTANCE_USIZE_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_USIZE_NUMBER
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperUsize>();
            BUILD_INSTANCE_USIZE_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_USIZE_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsObject {
    #[inline]
    pub unsafe fn build_fast_api_callback_options_void_c_type_info_builder_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperFastApiCallbackOptions>();
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_fast_api_callback_options_void_c_type_info_builder_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperFastApiCallbackOptions>();
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsValueVoid {
    #[inline]
    pub unsafe fn build_value_void_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperValue>();
            BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        rt::local!(
            v = CFunction::construct(self.fn_, BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS.p().cast())
        );
        *v
    }

    #[inline]
    pub unsafe fn build_value_void_number(&self) -> CFunction {
        if BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperValue>();
            BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        rt::local!(
            v = CFunction::construct(self.fn_, BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS.p().cast())
        );
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidValue {
    #[inline]
    pub unsafe fn build_value_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_VALUE_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_VALUE_BIGINT
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperValue>();
            BUILD_INSTANCE_VALUE_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_VALUE_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_value_number(&self) -> CFunction {
        if BUILD_INSTANCE_VALUE_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_VALUE_NUMBER
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperValue>();
            BUILD_INSTANCE_VALUE_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_VALUE_NUMBER.p().cast()));
        *v
    }
}

pub static BUILD_INSTANCE_VALUE_BIGINT: rt::Global<CFunctionInfoImplVoidValueBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsIsizeNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_USIZE_NUMBER_FAST_API_CALLBACK_OPTIONS: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsUsizeNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_NUMBER: rt::Global<CFunctionInfoImplU32NumberFastOneByteString> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_NUMBER: rt::Global<CFunctionInfoImplF64NumberFastOneByteString> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_NUMBER_VOID_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsF32Number_3> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_BIGINT_VOID: rt::Global<CFunctionInfoImplVoidF32BigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_NUMBER: rt::Global<CFunctionInfoImplUsizeNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_BIGINT: rt::Global<CFunctionInfoImplI32FastOneByteStringBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_NUMBER_VOID: rt::Global<CFunctionInfoImplVoidBoolNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_BIGINT_VOID: rt::Global<CFunctionInfoImplVoidU32BigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_BIGINT_BOOL: rt::Global<CFunctionInfoImplBoolBigIntBool> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_NUMBER_VOID: rt::Global<CFunctionInfoImplVoidI32Number> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_NUMBER_F64_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsF64Number> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_BIGINT_VOID: rt::Global<CFunctionInfoImplVoidF64BigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_BIGINT_U32_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsU32U32> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_I32_NUMBER: rt::Global<CFunctionInfoImplI32FastOneByteStringNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER: rt::Global<CFunctionInfoImplVoidValueNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_BIGINT_VOID: rt::Global<CFunctionInfoImplVoidBoolBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_BIGINT_U32: rt::Global<CFunctionInfoImplU32BigIntU32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_NUMBER_BOOL_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsBoolNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_USIZE_BIGINT_FAST_API_CALLBACK_OPTIONS: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsUsizeBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_NUMBER_I32_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsI32Number> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_NUMBER_U32: rt::Global<CFunctionInfoImplU32NumberU32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER: rt::Global<CFunctionInfoImplIsizeNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_USIZE_BIGINT: rt::Global<CFunctionInfoImplVoidUsizeBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_BIGINT_I32_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsI32BigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_BIGINT_F64: rt::Global<CFunctionInfoImplF64BigIntF64> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER: rt::Global<CFunctionInfoImplBoolNumberFastOneByteString> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_BIGINT: rt::Global<CFunctionInfoImplBoolBigIntFastOneByteString> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_NUMBER_VOID: rt::Global<CFunctionInfoImplVoidF32Number> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT: rt::Global<CFunctionInfoImplF64BigIntFastOneByteString> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_NUMBER: rt::Global<CFunctionInfoImplVoidIsizeNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_NUMBER_VOID_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsBoolNumber_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_BIGINT_I32: rt::Global<CFunctionInfoImplI32I32BigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_USIZE_NUMBER: rt::Global<CFunctionInfoImplVoidUsizeNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_NUMBER_VOID: rt::Global<CFunctionInfoImplVoidF64Number> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_NUMBER_VOID: rt::Global<CFunctionInfoImplVoidU32Number> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_NUMBER_BOOL: rt::Global<CFunctionInfoImplBoolNumberBool> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_BIGINT_VOID_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsU32Void> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_BIGINT: rt::Global<
    CFunctionInfoImplVoidFastOneByteStringBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_NUMBER_U32_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsU32U32_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_NUMBER: rt::Global<CFunctionInfoImplF32NumberFastOneByteString> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_BIGINT_F64_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsF64BigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_BIGINT: rt::Global<
    CFunctionInfoImplVoidPtrBigIntFastOneByteString,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_BIGINT_F32: rt::Global<CFunctionInfoImplF32BigIntF32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_BIGINT_FAST_API_CALLBACK_OPTIONS: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsValueVoid,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_BIGINT_FAST_API_CALLBACK_OPTIONS: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsIsizeBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_BIGINT_VOID_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsBoolBigInt_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_BIGINT_F32_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsF32BigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_C_TYPE_INFO_BUILDER_NUMBER: rt::Global<
    CFunctionInfoImplVoidFastOneByteStringNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT: rt::Global<CFunctionInfoImplF32BigIntFastOneByteString> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_BIGINT_VOID: rt::Global<CFunctionInfoImplVoidI32BigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_NUMBER_VOID_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsF64Number_3> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_NUMBER_I32: rt::Global<CFunctionInfoImplI32I32Number> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_BIGINT: rt::Global<CFunctionInfoImplIsizeBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_BIGINT_BOOL_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsBoolBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_U32_BIGINT: rt::Global<CFunctionInfoImplU32BigIntFastOneByteString> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_NUMBER_F32: rt::Global<CFunctionInfoImplF32NumberF32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_NUMBER_VOID_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsU32Void_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_NUMBER_F64: rt::Global<CFunctionInfoImplF64NumberF64> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_BIGINT_VOID_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsF32BigInt_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER_FAST_API_CALLBACK_OPTIONS: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsValueVoid_2,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_USIZE_BIGINT: rt::Global<CFunctionInfoImplUsizeBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_BIGINT: rt::Global<CFunctionInfoImplVoidIsizeBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_BIGINT_VOID_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsF64BigInt_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER: rt::Global<
    CFunctionInfoImplVoidFastApiCallbackOptionsNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F32_NUMBER_F32_2: rt::Global<CFunctionInfoImplFastApiCallbackOptionsF32Number> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT: rt::Global<
    CFunctionInfoImplVoidFastApiCallbackOptionsBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_NUMBER: rt::Global<
    CFunctionInfoImplVoidPtrNumberFastOneByteString,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_BIGINT_F64_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F32_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_NUMBER_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_NUMBER_F32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_BIGINT_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_BIGINT_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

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

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_VOID_PTR_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_NUMBER_U32_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_ISIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BOOL_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_F64_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_ISIZE_NUMBER_FAST_API_CALLBACK_OPTIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_BIGINT_F64_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_BIGINT_U32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_BIGINT_U32_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();
