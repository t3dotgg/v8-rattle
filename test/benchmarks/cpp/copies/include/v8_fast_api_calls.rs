// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilderWithFunctionFastApiCallbackOptionsFastOneByteString,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsValueU32,
    CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsValue,
    CFunctionInfoImplFastApiCallbackOptionsFastOneByteStringBigInt,
    CFunctionInfoImplFastApiCallbackOptionsFastOneByteStringNumber, CFunctionInfoImplFastApiCallbackOptionsValueU32,
    CFunctionInfoImplFastApiCallbackOptionsValueU32_2, CFunctionInfoImplVoidFastApiCallbackOptionsBigInt_2,
    CFunctionInfoImplVoidFastApiCallbackOptionsNumber_2, TypeInfoHelperFastApiCallbackOptions,
    TypeInfoHelperFastOneByteString, TypeInfoHelperU32, TypeInfoHelperValue, TypeInfoHelperVoid,
};
use rt::{Place as _, Ptr, Text as _};

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsFastOneByteString {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT
                .p()
                .construct::<TypeInfoHelperU32, TypeInfoHelperValue, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_number(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER
                .p()
                .construct::<TypeInfoHelperU32, TypeInfoHelperValue, TypeInfoHelperFastOneByteString>();
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsValueU32 {
    #[inline]
    pub unsafe fn build_value_u32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_VALUE_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_VALUE_BIGINT.p().construct::<TypeInfoHelperU32, TypeInfoHelperValue, TypeInfoHelperValue>();
            BUILD_INSTANCE_VALUE_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_VALUE_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_value_u32_number(&self) -> CFunction {
        if BUILD_INSTANCE_VALUE_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_VALUE_NUMBER.p().construct::<TypeInfoHelperU32, TypeInfoHelperValue, TypeInfoHelperValue>();
            BUILD_INSTANCE_VALUE_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_VALUE_NUMBER.p().cast()));
        *v
    }
}

impl CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsValue {
    #[inline]
    pub unsafe fn build_fast_api_callback_options_void_c_type_info_builder_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT
                .p()
                .construct::<TypeInfoHelperVoid, TypeInfoHelperValue, TypeInfoHelperFastApiCallbackOptions>();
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
                .construct::<TypeInfoHelperVoid, TypeInfoHelperValue, TypeInfoHelperFastApiCallbackOptions>();
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER.p().cast()));
        *v
    }
}

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsFastOneByteStringBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_BIGINT: rt::Global<CFunctionInfoImplFastApiCallbackOptionsValueU32> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER: rt::Global<CFunctionInfoImplFastApiCallbackOptionsValueU32_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT: rt::Global<
    CFunctionInfoImplVoidFastApiCallbackOptionsBigInt_2,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsFastOneByteStringNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER: rt::Global<
    CFunctionInfoImplVoidFastApiCallbackOptionsNumber_2,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();
