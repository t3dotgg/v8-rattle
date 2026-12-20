// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Data;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfo {
    pub type_: CTypeInfo_Type,
    pub flags_: CTypeInfo_Flags,
}

pub type CTypeInfo_Type = u8;
pub mod c_type_info_type {
    pub const kVoid: u8 = 0;
    pub const kBool: u8 = 1;
    pub const kUint8: u8 = 2;
    pub const kInt32: u8 = 3;
    pub const kUint32: u8 = 4;
    pub const kInt64: u8 = 5;
    pub const kUint64: u8 = 6;
    pub const kFloat32: u8 = 7;
    pub const kFloat64: u8 = 8;
    pub const kPointer: u8 = 9;
    pub const kV8Value: u8 = 10;
    pub const kSeqOneByteString: u8 = 11;
    pub const kApiObject: u8 = 12;
    pub const kAny: u8 = 13;
}

impl CTypeInfo {
    // kCallbackOptionsType is not part of the Type enum
    // because it is only used internally. Use value 255 that is larger
    // than any valid Type enum.
    pub const kCallbackOptionsType: CTypeInfo_Type = 255;
}

pub type CTypeInfo_Flags = u8;
pub mod c_type_info_flags {
    pub const kNone: u8 = 0;
    pub const kAllowSharedBit: u8 = 1 << 0;
    pub const kEnforceRangeBit: u8 = 1 << 1;
    pub const kClampBit: u8 = 1 << 2;
    pub const kIsRestrictedBit: u8 = 1 << 3;
}

impl CTypeInfo {
    #[inline]
    pub unsafe fn new(type_: CTypeInfo_Type, flags: CTypeInfo_Flags) -> Self { Self { type_, flags_: flags } }

    #[inline]
    pub unsafe fn GetType(self) -> CTypeInfo_Type { self.type_ }

    #[inline]
    pub unsafe fn GetFlags(self) -> CTypeInfo_Flags { self.flags_ }

    #[inline]
    pub unsafe fn IsFloatingPointType(type_: CTypeInfo_Type) -> bool {
        type_ == c_type_info_type::kFloat32 || type_ == c_type_info_type::kFloat64
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastOneByteString {
    pub data: *const i8,
    pub length: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfo {
    pub return_info_: CTypeInfo,
    pub repr_: CFunctionInfo_Int64Representation,
    pub arg_count_: u32,
    pub arg_info_: *const CTypeInfo,
}

pub type CFunctionInfo_Int64Representation = u8;
pub mod c_function_info_int64_representation {
    pub const kNumber: u8 = 0;
    pub const kBigInt: u8 = 1;
}

impl CFunctionInfo {
    #[inline]
    pub unsafe fn ReturnInfo(this: *const Self) -> *const CTypeInfo { &raw const (*this).return_info_ }

    // The argument count, not including the v8::FastApiCallbackOptions
    // if present.
    #[inline]
    pub unsafe fn ArgumentCount(self) -> u32 {
        if self.HasOptions() { self.arg_count_.wrapping_sub(1) } else { self.arg_count_ }
    }

    #[inline]
    pub unsafe fn GetInt64Representation(self) -> CFunctionInfo_Int64Representation { self.repr_ }

    #[inline]
    pub unsafe fn HasOptions(self) -> bool {
        // The options arg is always the last one.
        self.arg_count_ > 0
            && (*self.arg_info_.offset(self.arg_count_.wrapping_sub(1) as isize)).GetType()
                == CTypeInfo::kCallbackOptionsType
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunction {
    pub address_: *const rt::c_void,
    pub type_info_: *const CFunctionInfo,
}

impl CFunction {
    #[inline]
    pub unsafe fn ReturnInfo(self) -> *const CTypeInfo { CFunctionInfo::ReturnInfo(self.type_info_) }

    #[inline]
    pub unsafe fn ArgumentInfo(self, index: u32) -> *const CTypeInfo {
        CFunctionInfo::ArgumentInfo(self.type_info_, index)
    }

    #[inline]
    pub unsafe fn ArgumentCount(self) -> u32 { (*self.type_info_).ArgumentCount() }

    #[inline]
    pub unsafe fn GetAddress(self) -> *const rt::c_void { self.address_ }

    #[inline]
    pub unsafe fn GetTypeInfo(self) -> *const CFunctionInfo { self.type_info_ }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_161ef(
        func: Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = CFunction_ArgUnwrap_fn::Make(func, int64_rep);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunction_ArgUnwrap_fn {
    pub _empty: u8,
}

// *
// A struct which may be passed to a fast call callback, like so:
// \code
//   void FastMethodWithOptions(int param, FastApiCallbackOptions& options);
// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallbackOptions {
    pub isolate: *mut Isolate,
    // *
    // The `data` passed to the FunctionTemplate constructor, or `undefined`.
    pub data_: Local_Data,
}

impl FastApiCallbackOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { isolate: std::ptr::null_mut::<Isolate>(), data_: Local_Data::new() } }

    // *
    // Creates a new instance of FastApiCallbackOptions for testing purpose.  The
    // returned instance may be filled with mock data.
    #[inline]
    pub unsafe fn CreateForTesting(isolate: *mut Isolate) -> Self { Self::new() }

    #[inline(always)]
    pub unsafe fn DataV2(self) -> Local_Data { self.data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_ae6c {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_cd2d {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

impl CFunctionInfoImpl_1_ae6c {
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
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_cd2d {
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
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_bool {
    pub _empty: u8,
}

impl TypeInfoHelper_bool {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kBool }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_f64 {
    pub _empty: u8,
}

impl TypeInfoHelper_f64 {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kFloat64 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_f32 {
    pub _empty: u8,
}

impl TypeInfoHelper_f32 {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kFloat32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_i32 {
    pub _empty: u8,
}

impl TypeInfoHelper_i32 {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kInt32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_isize {
    pub _empty: u8,
}

impl TypeInfoHelper_isize {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kInt64 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_u32 {
    pub _empty: u8,
}

impl TypeInfoHelper_u32 {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kUint32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_usize {
    pub _empty: u8,
}

impl TypeInfoHelper_usize {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kUint64 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_Local_Object {
    pub _empty: u8,
}

impl TypeInfoHelper_Local_Object {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kV8Value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_Local_Value {
    pub _empty: u8,
}

impl TypeInfoHelper_Local_Value {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kV8Value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_void_ptr {
    pub _empty: u8,
}

impl TypeInfoHelper_void_ptr {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kPointer }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_void {
    pub _empty: u8,
}

impl TypeInfoHelper_void {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kVoid }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_FastApiCallbackOptions_ref {
    pub _empty: u8,
}

impl TypeInfoHelper_FastApiCallbackOptions_ref {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { CTypeInfo::kCallbackOptionsType }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelper_FastOneByteString_ref {
    pub _empty: u8,
}

impl TypeInfoHelper_FastOneByteString_ref {
    #[inline]
    pub unsafe fn Type() -> CTypeInfo_Type { c_type_info_type::kSeqOneByteString }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_FastOneByteString_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_FastApiCallbackOptions_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_Local_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_Local_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_void {
    pub _empty: u8,
}

impl CTypeInfoBuilder_bool {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_bool::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_FastOneByteString_ref {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_FastOneByteString_ref::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_f64 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_f64::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_f32 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_f32::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_i32 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_i32::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_isize {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_isize::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_u32 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_u32::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_usize {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_usize::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_FastApiCallbackOptions_ref {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_FastApiCallbackOptions_ref::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_Local_Object {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_Local_Object::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_Local_Value {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_Local_Value::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_void_ptr {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_void_ptr::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_void {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_void::Type(), kFlags)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_d2c8 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_3f67 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_7fca {
    pub fn_: *const rt::c_void,
}

impl CFunctionBuilderWithFunction_d2c8 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_3f67 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_7fca {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }

    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7fca_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_ae6c::ctor(CFunctionBuilderWithFunction_7fca_Build_1_instance.p());
            CFunctionBuilderWithFunction_7fca_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7fca_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7fca_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_cd2d::ctor(CFunctionBuilderWithFunction_7fca_Build_0_instance.p());
            CFunctionBuilderWithFunction_7fca_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7fca_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

pub static CFunctionBuilderWithFunction_7fca_Build_1_instance: rt::Global<CFunctionInfoImpl_1_ae6c> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_7fca_Build_0_instance: rt::Global<CFunctionInfoImpl_0_cd2d> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_7fca_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_7fca_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilder {
    pub _empty: u8,
}

impl CFunctionBuilder {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn Fn__void_6149(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_d2c8 {
        CFunctionBuilderWithFunction_d2c8::new(
            rt::fn_address_with(fn_, rt::Signature::new(3, 0b10, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__void_6114(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_3f67 {
        CFunctionBuilderWithFunction_3f67::new(
            rt::fn_address_with(fn_, rt::Signature::new(3, 0b10, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__void_9c4f(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_7fca {
        CFunctionBuilderWithFunction_7fca::new(rt::fn_address(fn_) as *const rt::c_void)
    }
}

impl CFunction_ArgUnwrap_fn {
    // static
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_7fca::Build_0(&mut CFunctionBuilder::Fn__void_9c4f(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_7fca::Build_1(&mut CFunctionBuilder::Fn__void_9c4f(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

pub const kFastAPIPointerTag: u16 = 40 - 1;
