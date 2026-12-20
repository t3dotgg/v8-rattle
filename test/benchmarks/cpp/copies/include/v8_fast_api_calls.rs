// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilder, CFunctionBuilderWithFunction_13b1, CFunctionBuilderWithFunction_8bb3,
    CFunctionBuilderWithFunction_9f96, CFunctionInfo, CFunctionInfoImpl_0_11bc, CFunctionInfoImpl_0_1782,
    CFunctionInfoImpl_0_c979, CFunctionInfoImpl_1_3cf9, CFunctionInfoImpl_1_6cdc, CFunctionInfoImpl_1_e17c,
    CFunctionInfo_Int64Representation, CFunction_ArgUnwrap, FastApiCallbackOptions, FastOneByteString,
    c_function_info_int64_representation, v8_CFunction_ArgUnwrap_fn_3e15e, v8_CFunction_ArgUnwrap_fn_89701,
};
use crate::include::v8_local_handle::Local;
use crate::include::v8_value::Value;

impl CFunction {
    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_58435(
        func: Option<unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_3e15e::v8_Make_fn_Int64Representation_cd87f(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_7295f(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_89701::v8_Make_fn_Int64Representation_54fa0(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_d2670(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = CFunction_ArgUnwrap::<Option<unsafe fn(usize, *mut FastApiCallbackOptions)>>::v8_Make_fn_Int64Representation_cd1ed(func, int64_rep);
        result
    }
}

impl CFunctionBuilderWithFunction_13b1 {
    #[inline]
    pub unsafe fn internal_Build_1_693_e7019(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_13b1_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_6cdc::internal_ctor_33f29(CFunctionBuilderWithFunction_13b1_Build_1_instance.p());
            CFunctionBuilderWithFunction_13b1_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_13b1_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_4df1f(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_13b1_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_c979::internal_ctor_33f29(CFunctionBuilderWithFunction_13b1_Build_0_instance.p());
            CFunctionBuilderWithFunction_13b1_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_13b1_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_9f96 {
    #[inline]
    pub unsafe fn internal_Build_1_693_698fe(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_9f96_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_3cf9::internal_ctor_7ff5b(CFunctionBuilderWithFunction_9f96_Build_1_instance.p());
            CFunctionBuilderWithFunction_9f96_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_9f96_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_07ce4(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_9f96_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_11bc::internal_ctor_7ff5b(CFunctionBuilderWithFunction_9f96_Build_0_instance.p());
            CFunctionBuilderWithFunction_9f96_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_9f96_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_8bb3 {
    #[inline]
    pub unsafe fn internal_Build_1_693_75afa(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_8bb3_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_e17c::internal_ctor_57849(CFunctionBuilderWithFunction_8bb3_Build_1_instance.p());
            CFunctionBuilderWithFunction_8bb3_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_8bb3_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_612df(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_8bb3_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_1782::internal_ctor_57849(CFunctionBuilderWithFunction_8bb3_Build_0_instance.p());
            CFunctionBuilderWithFunction_8bb3_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_8bb3_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

pub static CFunctionBuilderWithFunction_13b1_Build_1_instance: rt::Global<CFunctionInfoImpl_1_6cdc> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_9f96_Build_1_instance: rt::Global<CFunctionInfoImpl_1_3cf9> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_9f96_Build_0_instance: rt::Global<CFunctionInfoImpl_0_11bc> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_8bb3_Build_1_instance: rt::Global<CFunctionInfoImpl_1_e17c> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_13b1_Build_0_instance: rt::Global<CFunctionInfoImpl_0_c979> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_8bb3_Build_0_instance: rt::Global<CFunctionInfoImpl_0_1782> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_8bb3_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_8bb3_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_9f96_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_9f96_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_13b1_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_13b1_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

impl v8_CFunction_ArgUnwrap_fn_3e15e {
    // static
    pub unsafe fn v8_Make_fn_Int64Representation_cd87f(
        func: Option<unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_13b1::internal_Build_0_693_4df1f(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32,
                    u32,
                    Value,
                    *const FastOneByteString,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_13b1::internal_Build_1_693_e7019(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32,
                u32,
                Value,
                *const FastOneByteString,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_89701 {
    pub unsafe fn v8_Make_fn_Int64Representation_54fa0(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_9f96::internal_Build_0_693_07ce4(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32,
                    u32,
                    Value,
                    Local<Value>,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_9f96::internal_Build_1_693_698fe(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32,
                u32,
                Value,
                Local<Value>,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize, *mut FastApiCallbackOptions)>> {
    pub unsafe fn v8_Make_fn_Int64Representation_cd1ed(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_8bb3::internal_Build_0_693_612df(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *mut FastApiCallbackOptions),
                    (),
                    Value,
                    *mut FastApiCallbackOptions,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_8bb3::internal_Build_1_693_75afa(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *mut FastApiCallbackOptions),
                (),
                Value,
                *mut FastApiCallbackOptions,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}
