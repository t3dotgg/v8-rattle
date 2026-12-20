// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderValue,
    CFunctionBuilderWithFunctionValueFastOneByteString, CFunctionBuilderWithFunctionValueValue, CFunctionInfo,
    CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderBigInt_2,
    CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderNumber_2,
    CFunctionInfoImplValueFastOneByteStringBigInt, CFunctionInfoImplValueFastOneByteStringNumber,
    CFunctionInfoImplValueValueBigInt, CFunctionInfoImplValueValueNumber, TypeInfoHelperFastApiCallbackOptions,
    TypeInfoHelperFastOneByteString, TypeInfoHelperU32, TypeInfoHelperValue, TypeInfoHelperVoid,
};

impl CFunctionBuilderWithFunctionValueFastOneByteString {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT_GUARD.begin() {
            CFunctionInfoImplValueFastOneByteStringBigInt::construct::<
                TypeInfoHelperU32,
                TypeInfoHelperValue,
                TypeInfoHelperFastOneByteString,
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
            CFunctionInfoImplValueFastOneByteStringNumber::construct::<
                TypeInfoHelperU32,
                TypeInfoHelperValue,
                TypeInfoHelperFastOneByteString,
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

impl CFunctionBuilderWithFunctionValueValue {
    #[inline]
    pub unsafe fn build_value_u32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_BIGINT_GUARD.begin() {
            CFunctionInfoImplValueValueBigInt::construct::<TypeInfoHelperU32, TypeInfoHelperValue, TypeInfoHelperValue>(
                BUILD_INSTANCE_VALUE_BIGINT.p(),
            );
            BUILD_INSTANCE_VALUE_BIGINT_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VALUE_BIGINT.p() as *const CFunctionInfo));
            *v
        }
    }

    #[inline]
    pub unsafe fn build_value_u32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_NUMBER_GUARD.begin() {
            CFunctionInfoImplValueValueNumber::construct::<TypeInfoHelperU32, TypeInfoHelperValue, TypeInfoHelperValue>(
                BUILD_INSTANCE_VALUE_NUMBER.p(),
            );
            BUILD_INSTANCE_VALUE_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VALUE_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderValue {
    #[inline]
    pub unsafe fn build_fast_api_callback_options_void_c_type_info_builder_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderBigInt_2::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperValue,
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
            CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderNumber_2::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperValue,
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

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT: rt::Global<CFunctionInfoImplValueFastOneByteStringBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_BIGINT: rt::Global<CFunctionInfoImplValueValueBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER: rt::Global<CFunctionInfoImplValueValueNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderBigInt_2,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER: rt::Global<CFunctionInfoImplValueFastOneByteStringNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderNumber_2,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();
