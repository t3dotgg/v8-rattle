// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilder, CFunctionInfo, CFunctionInfo_Int64Representation, CTypeInfo,
    CTypeInfoBuilder_FastApiCallbackOptions_ref, CTypeInfoBuilder_FastOneByteString_ref, CTypeInfoBuilder_Local_Value,
    CTypeInfoBuilder_u32, CTypeInfoBuilder_void, FastApiCallbackOptions, FastOneByteString,
    c_function_info_int64_representation,
};

impl CFunction {
    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_58435(
        func: Option<unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_3e15e::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_7295f(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_89701::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_d2670(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_7365d::Make(func, int64_rep);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_3e15e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_89701 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_7365d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_6cdc {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_3cf9 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_e17c {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_c979 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_11bc {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_1782 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

impl CFunctionInfoImpl_1_6cdc {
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
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_FastOneByteString_ref::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_3cf9 {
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
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_e17c {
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
            [CTypeInfoBuilder_Local_Value::Build(), CTypeInfoBuilder_FastApiCallbackOptions_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_c979 {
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
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_FastOneByteString_ref::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_11bc {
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
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_1782 {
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
            [CTypeInfoBuilder_Local_Value::Build(), CTypeInfoBuilder_FastApiCallbackOptions_ref::Build()];
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_13b1 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_9f96 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_8bb3 {
    pub fn_: *const rt::c_void,
}

impl CFunctionBuilderWithFunction_13b1 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_9f96 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_8bb3 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_13b1 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_13b1_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_6cdc::ctor(CFunctionBuilderWithFunction_13b1_Build_1_instance.p());
            CFunctionBuilderWithFunction_13b1_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_13b1_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_13b1_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_c979::ctor(CFunctionBuilderWithFunction_13b1_Build_0_instance.p());
            CFunctionBuilderWithFunction_13b1_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_13b1_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_9f96 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_9f96_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_3cf9::ctor(CFunctionBuilderWithFunction_9f96_Build_1_instance.p());
            CFunctionBuilderWithFunction_9f96_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_9f96_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_9f96_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_11bc::ctor(CFunctionBuilderWithFunction_9f96_Build_0_instance.p());
            CFunctionBuilderWithFunction_9f96_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_9f96_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_8bb3 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_8bb3_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_e17c::ctor(CFunctionBuilderWithFunction_8bb3_Build_1_instance.p());
            CFunctionBuilderWithFunction_8bb3_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_8bb3_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_8bb3_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_1782::ctor(CFunctionBuilderWithFunction_8bb3_Build_0_instance.p());
            CFunctionBuilderWithFunction_8bb3_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_8bb3_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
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

impl CFunctionBuilder {
    #[inline]
    pub unsafe fn Fn__u32_Local_Value_9726(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32>,
    ) -> CFunctionBuilderWithFunction_13b1 {
        CFunctionBuilderWithFunction_13b1::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__u32_Local_Value_74ea(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32>,
    ) -> CFunctionBuilderWithFunction_9f96 {
        CFunctionBuilderWithFunction_9f96::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_Local_Value_7f1f(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_8bb3 {
        CFunctionBuilderWithFunction_8bb3::new(rt::fn_address(fn_) as *const rt::c_void)
    }
}

impl v8_CFunction_ArgUnwrap_fn_3e15e {
    // static
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_13b1::Build_0(&mut CFunctionBuilder::Fn__u32_Local_Value_9726(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_13b1::Build_1(&mut CFunctionBuilder::Fn__u32_Local_Value_9726(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_89701 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_9f96::Build_0(&mut CFunctionBuilder::Fn__u32_Local_Value_74ea(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_9f96::Build_1(&mut CFunctionBuilder::Fn__u32_Local_Value_74ea(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_7365d {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_8bb3::Build_0(&mut CFunctionBuilder::Fn__void_Local_Value_7f1f(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_8bb3::Build_1(&mut CFunctionBuilder::Fn__void_Local_Value_7f1f(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}
