// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_value::Value;
use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_092f5, __Cr_integer_sequence_67d9b, __Cr_integer_sequence_6d1a1, __Cr_integer_sequence_b668b,
};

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
    /// This will be deprecated once all users have
    /// migrated from v8::ApiObject to v8::Local<v8::Value>.
    pub const kApiObject: u8 = 12;
    /// This is added to enable untyped representation of fast
    /// call arguments for test purposes. It can represent any of
    /// the other types stored in the same memory as a union
    /// (see AnyCType declared below). This allows for
    /// uniform passing of arguments w.r.t. their location
    /// (in a register or on the stack), independent of their
    /// actual type. It's currently used by the arm64 simulator
    /// and can be added to the other simulators as well when fast
    /// calls having both GP and FP params need to be supported.
    pub const kAny: u8 = 13;
}

impl CTypeInfo {
    /// kCallbackOptionsType is not part of the Type enum
    /// because it is only used internally. Use value 255 that is larger
    /// than any valid Type enum.
    pub const kCallbackOptionsType: CTypeInfo_Type = 255;
}

pub type CTypeInfo_Flags = u8;
pub mod c_type_info_flags {
    pub const kNone: u8 = 0;
    /// Must be an ArrayBuffer or TypedArray
    pub const kAllowSharedBit: u8 = 1 << 0;
    /// T must be integral
    pub const kEnforceRangeBit: u8 = 1 << 1;
    /// T must be integral
    pub const kClampBit: u8 = 1 << 2;
    /// T must be float or double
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
    /// Use numbers to represent 64 bit integers.
    pub const kNumber: u8 = 0;
    /// Use BigInts to represent 64 bit integers.
    pub const kBigInt: u8 = 1;
}

impl CFunctionInfo {
    #[inline]
    pub unsafe fn ReturnInfo(this: *const Self) -> *const CTypeInfo { &raw const (*this).return_info_ }

    /// The argument count, not including the v8::FastApiCallbackOptions
    /// if present.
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
        let result = v8_CFunction_ArgUnwrap_fn_4765e::v8_Make_fn_Int64Representation_7bb0d(func, int64_rep);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunction_ArgUnwrap<F> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<F>,
}

pub type v8_CFunction_ArgUnwrap_fn_df0c5 = CFunction_ArgUnwrap<Option<unsafe fn(usize, bool) -> bool>>;

pub type v8_CFunction_ArgUnwrap_fn_c2036 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool>>;

pub type v8_CFunction_ArgUnwrap_fn_9efb0 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> bool>>;

pub type v8_CFunction_ArgUnwrap_fn_06979 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool>>;

pub type v8_CFunction_ArgUnwrap_fn_c98e6 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool>>;

pub type v8_CFunction_ArgUnwrap_fn_2625b = CFunction_ArgUnwrap<
    Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool>,
>;

pub type v8_CFunction_ArgUnwrap_fn_7f827 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> f64>>;

pub type v8_CFunction_ArgUnwrap_fn_ec9b0 = CFunction_ArgUnwrap<Option<unsafe fn(usize, f64) -> f64>>;

pub type v8_CFunction_ArgUnwrap_fn_7ab4f =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> f64>>;

pub type v8_CFunction_ArgUnwrap_fn_7cef6 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>>;

pub type v8_CFunction_ArgUnwrap_fn_86f52 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>>;

pub type v8_CFunction_ArgUnwrap_fn_c6f97 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>>;

pub type v8_CFunction_ArgUnwrap_fn_b8f41 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>>;

pub type v8_CFunction_ArgUnwrap_fn_450b4 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> f32>>;

pub type v8_CFunction_ArgUnwrap_fn_21239 = CFunction_ArgUnwrap<Option<unsafe fn(usize, f32) -> f32>>;

pub type v8_CFunction_ArgUnwrap_fn_36c25 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> f32>>;

pub type v8_CFunction_ArgUnwrap_fn_2729b =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> i32>>;

pub type v8_CFunction_ArgUnwrap_fn_b744b = CFunction_ArgUnwrap<Option<unsafe fn(usize, i32) -> i32>>;

pub type v8_CFunction_ArgUnwrap_fn_72fac = CFunction_ArgUnwrap<
    Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
>;

pub type v8_CFunction_ArgUnwrap_fn_87c1e =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>>;

pub type v8_CFunction_ArgUnwrap_fn_5d3d5 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>>;

pub type v8_CFunction_ArgUnwrap_fn_b8d95 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32>>;

pub type v8_CFunction_ArgUnwrap_fn_0be96 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32>>;

pub type v8_CFunction_ArgUnwrap_fn_44f28 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> i32>>;

pub type v8_CFunction_ArgUnwrap_fn_1c4e2 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> isize>>;

pub type v8_CFunction_ArgUnwrap_fn_9ca20 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> u32>>;

pub type v8_CFunction_ArgUnwrap_fn_eb5e9 = CFunction_ArgUnwrap<Option<unsafe fn(usize, u32) -> u32>>;

pub type v8_CFunction_ArgUnwrap_fn_4a9d4 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32>>;

pub type v8_CFunction_ArgUnwrap_fn_3e15e =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32>>;

pub type v8_CFunction_ArgUnwrap_fn_89701 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32>>;

pub type v8_CFunction_ArgUnwrap_fn_347f6 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> usize>>;

pub type v8_CFunction_ArgUnwrap_fn_1a5cb =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions)>>;

pub type v8_CFunction_ArgUnwrap_fn_e5b5f =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions)>>;

pub type v8_CFunction_ArgUnwrap_fn_40c52 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions)>>;

pub type v8_CFunction_ArgUnwrap_fn_47d47 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions)>>;

pub type v8_CFunction_ArgUnwrap_fn_4765e =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions)>>;

pub type v8_CFunction_ArgUnwrap_fn_4eb09 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, isize, *mut FastApiCallbackOptions)>>;

pub type v8_CFunction_ArgUnwrap_fn_db573 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions)>>;

pub type v8_CFunction_ArgUnwrap_fn_b75df =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>>;

pub type v8_CFunction_ArgUnwrap_fn_25807 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void>>;

pub type v8_CFunction_ArgUnwrap_fn_acf3a =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void>>;

pub type v8_CFunction_ArgUnwrap_fn_e7f30 =
    CFunction_ArgUnwrap<Option<unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void>>;

/// *
/// A struct which may be passed to a fast call callback, like so:
/// \code
///   void FastMethodWithOptions(int param, FastApiCallbackOptions& options);
/// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallbackOptions {
    pub isolate: *mut Isolate,
    /// *
    /// The `data` passed to the FunctionTemplate constructor, or `undefined`.
    pub data_: Local<Data>,
}

impl FastApiCallbackOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { isolate: std::ptr::null_mut::<Isolate>(), data_: Local::<Data>::new() } }

    /// *
    /// Creates a new instance of FastApiCallbackOptions for testing purpose.  The
    /// returned instance may be filled with mock data.
    #[inline]
    pub unsafe fn CreateForTesting(isolate: *mut Isolate) -> Self { Self::new() }

    /// *
    /// The `data` passed to the FunctionTemplate constructor as `v8::Data`.
    #[inline(always)]
    pub unsafe fn DataV2(self) -> Local<Data> { self.data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionInfoImpl_e3e55<const Representation: u8, RetBuilder, ArgBuilders0, ArgBuilders1> {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

pub type CFunctionInfoImpl_1_6557 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionInfoImpl_6df77<const Representation: u8, RetBuilder, ArgBuilders0, ArgBuilders1> {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

pub type CFunctionInfoImpl_1_5adb = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

pub type CFunctionInfoImpl_1_2a7c = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_1_50ba = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_1_01db = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionInfoImpl_de17d<const Representation: u8, RetBuilder, ArgBuilders1, ArgBuilders2> {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders1, ArgBuilders2)>,
}

pub type CFunctionInfoImpl_1_11b7 = internal_CFunctionInfoImpl_de17d<
    1,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
>;

pub type CFunctionInfoImpl_1_598f = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_1_9dc2 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionInfoImpl_1_90e8 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionInfoImpl_371bf<
    const Representation: u8,
    RetBuilder,
    ArgBuilders2,
    ArgBuilders3,
    ArgBuilders4,
    ArgBuilders5,
    ArgBuilders6,
> {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 8],
    pub _of:
        std::marker::PhantomData<(RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6)>,
}

pub type CFunctionInfoImpl_1_042e = internal_CFunctionInfoImpl_371bf<
    1,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionInfoImpl_b0deb<
    const Representation: u8,
    RetBuilder,
    ArgBuilders2,
    ArgBuilders3,
    ArgBuilders4,
    ArgBuilders5,
    ArgBuilders6,
> {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 7],
    pub _of:
        std::marker::PhantomData<(RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6)>,
}

pub type CFunctionInfoImpl_1_f4a4 = internal_CFunctionInfoImpl_b0deb<
    1,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionInfoImpl_82943<const Representation: u8> {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 6],
}

pub type CFunctionInfoImpl_1_25ce = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
>;

pub type CFunctionInfoImpl_1_de52 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionInfoImpl_1_9b88 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_1_9023 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionInfoImpl_1_e692 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionInfoImpl_1_34d4 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionInfoImpl_adf73<const Representation: u8> {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 10],
}

pub type CFunctionInfoImpl_1_5fc4 = internal_CFunctionInfoImpl_371bf<
    1,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_1_8996 = internal_CFunctionInfoImpl_b0deb<
    1,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImpl_1_b5aa = internal_CFunctionInfoImpl_de17d<
    1,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_1_fd53 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionInfoImpl_1_7cc7 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionInfoImpl_1_723b = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionInfoImpl_eb109<const Representation: u8> {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 1],
}

pub type CFunctionInfoImpl_1_e098 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_1_59ac = internal_CFunctionInfoImpl_de17d<
    1,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<isize>,
>;

pub type CFunctionInfoImpl_1_dad1 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_1_fe64 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_1_aeb7 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_1_6cdc = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_1_3cf9 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionInfoImpl_1_aa68 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_1_4f6b = internal_CFunctionInfoImpl_de17d<
    1,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<usize>,
>;

pub type CFunctionInfoImpl_1_7de5 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_1_df5a = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImpl_1_1c16 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
>;

pub type CFunctionInfoImpl_1_285f = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

pub type CFunctionInfoImpl_1_5eb1 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

pub type CFunctionInfoImpl_1_dfa1 = internal_CFunctionInfoImpl_de17d<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
>;

pub type CFunctionInfoImpl_1_8cf7 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_1_7a0d = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionInfoImpl_1_6799 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionInfoImpl_1_088a = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionInfoImpl_1_aa4e = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionInfoImpl_1_ae6c = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionInfoImpl_1_2d53 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionInfoImpl_1_3d97 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<isize>,
>;

pub type CFunctionInfoImpl_1_827d = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<isize>,
>;

pub type CFunctionInfoImpl_1_029f = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_1_a977 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_1_b9a0 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<usize>,
>;

pub type CFunctionInfoImpl_1_b0dc = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<usize>,
>;

pub type CFunctionInfoImpl_1_bed5 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImpl_1_f709 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
>;

pub type CFunctionInfoImpl_1_4128 = internal_CFunctionInfoImpl_e3e55<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionInfoImpl_1_52d2 = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionInfoImpl_1_e17c = internal_CFunctionInfoImpl_6df77<
    1,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImpl_0_d77c = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

pub type CFunctionInfoImpl_0_c711 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

pub type CFunctionInfoImpl_0_ca96 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_0_b263 = internal_CFunctionInfoImpl_de17d<
    0,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_d30bf<i32, 2>,
>;

pub type CFunctionInfoImpl_0_bac3 = internal_CFunctionInfoImpl_de17d<
    0,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_d30bf<isize, 2>,
>;

pub type CFunctionInfoImpl_0_118f = internal_CFunctionInfoImpl_de17d<
    0,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_d30bf<u32, 2>,
>;

pub type CFunctionInfoImpl_0_3580 = internal_CFunctionInfoImpl_de17d<
    0,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_d30bf<usize, 2>,
>;

pub type CFunctionInfoImpl_0_398d = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_0_0b4b = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionInfoImpl_0_0d77 = internal_CFunctionInfoImpl_de17d<
    0,
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionInfoImpl_e7189<ArgBuilders3> {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 5],
    pub _of: std::marker::PhantomData<ArgBuilders3>,
}

pub type CFunctionInfoImpl_0_e253 = internal_CFunctionInfoImpl_e7189<v8_CTypeInfoBuilder_d30bf<i32, 4>>;

pub type CFunctionInfoImpl_0_68d5 = internal_CFunctionInfoImpl_e7189<v8_CTypeInfoBuilder_d30bf<isize, 4>>;

pub type CFunctionInfoImpl_0_0f1d = internal_CFunctionInfoImpl_e7189<v8_CTypeInfoBuilder_d30bf<u32, 4>>;

pub type CFunctionInfoImpl_0_06c0 = internal_CFunctionInfoImpl_e7189<v8_CTypeInfoBuilder_d30bf<usize, 4>>;

pub type CFunctionInfoImpl_0_070a = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_0_187a = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionInfoImpl_0_7d8c = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionInfoImpl_0_f9df = internal_CFunctionInfoImpl_371bf<
    0,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionInfoImpl_0_7a2e = internal_CFunctionInfoImpl_b0deb<
    0,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionInfoImpl_0_57d5 = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
>;

pub type CFunctionInfoImpl_0_a924 = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionInfoImpl_0_7ef5 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_0_34cd = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionInfoImpl_0_4165 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionInfoImpl_0_051f = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_0_ee63 = internal_CFunctionInfoImpl_b0deb<
    0,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_d30bf<i32, 2>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_d30bf<u32, 2>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImpl_0_e8d8 = internal_CFunctionInfoImpl_371bf<
    0,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_0_8915 = internal_CFunctionInfoImpl_b0deb<
    0,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImpl_0_7dc0 = internal_CFunctionInfoImpl_de17d<
    0,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_0_e5ca = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionInfoImpl_0_aa32 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionInfoImpl_0_218b = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImpl_0_892d = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_0_cdf0 = internal_CFunctionInfoImpl_de17d<
    0,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<isize>,
>;

pub type CFunctionInfoImpl_0_ba26 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_0_06ee = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_0_25fe = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_0_c979 = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_0_11bc = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionInfoImpl_0_73a4 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_0_1999 = internal_CFunctionInfoImpl_de17d<
    0,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<usize>,
>;

pub type CFunctionInfoImpl_0_c171 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_0_8333 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImpl_0_5e5a = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
>;

pub type CFunctionInfoImpl_0_7a18 = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

pub type CFunctionInfoImpl_0_d572 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

pub type CFunctionInfoImpl_0_fbe6 = internal_CFunctionInfoImpl_de17d<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
>;

pub type CFunctionInfoImpl_0_5e88 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionInfoImpl_0_63f6 = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_d30bf<f64, 8>,
>;

pub type CFunctionInfoImpl_0_029e = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionInfoImpl_0_85db = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionInfoImpl_0_61be = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_d30bf<f32, 8>,
>;

pub type CFunctionInfoImpl_0_0200 = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionInfoImpl_0_fd5d = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionInfoImpl_0_cd2d = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionInfoImpl_0_d522 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionInfoImpl_0_6d84 = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<isize>,
>;

pub type CFunctionInfoImpl_0_e5d4 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<isize>,
>;

pub type CFunctionInfoImpl_0_404b = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_0_a627 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionInfoImpl_0_4702 = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<usize>,
>;

pub type CFunctionInfoImpl_0_744d = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<usize>,
>;

pub type CFunctionInfoImpl_0_d730 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImpl_0_9611 = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
>;

pub type CFunctionInfoImpl_0_7174 = internal_CFunctionInfoImpl_e3e55<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionInfoImpl_0_3f4a = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionInfoImpl_0_1782 = internal_CFunctionInfoImpl_6df77<
    0,
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<bool>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<bool>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_1fbe5(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<bool>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<bool>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_9b135(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<bool>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_f5661(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<bool>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<u32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_1b3ab(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<bool>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<Local<Value>>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_d7c4f(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<Local<Value>>::v8_Build_e1caa(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_de17d<
        Representation,
        v8_CTypeInfoBuilder_1571b<bool>,
        v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
        v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_ccfa3(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*mut rt::c_void>::v8_Build_74b73(),
            v8_CTypeInfoBuilder_1571b::<*mut rt::c_void>::v8_Build_74b73(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_64e51(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<f64>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_b8bbd(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<f64>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_d4f97(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_371bf<
        Representation,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<isize>,
        v8_CTypeInfoBuilder_1571b<usize>,
        v8_CTypeInfoBuilder_1571b<f32>,
        v8_CTypeInfoBuilder_1571b<f64>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_6dfb7(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            8,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<isize>::v8_Build_63c59(),
            v8_CTypeInfoBuilder_1571b::<usize>::v8_Build_b58eb(),
            v8_CTypeInfoBuilder_1571b::<f32>::v8_Build_e40db(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_b0deb<
        Representation,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<isize>,
        v8_CTypeInfoBuilder_1571b<usize>,
        v8_CTypeInfoBuilder_1571b<f32>,
        v8_CTypeInfoBuilder_1571b<f64>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_6208f(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            7,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<isize>::v8_Build_63c59(),
            v8_CTypeInfoBuilder_1571b::<usize>::v8_Build_b58eb(),
            v8_CTypeInfoBuilder_1571b::<f32>::v8_Build_e40db(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
        ];
    }
}

impl<const Representation: u8> internal_CFunctionInfoImpl_82943<Representation> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            6,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<isize>::v8_Build_63c59(),
            v8_CTypeInfoBuilder_1571b::<usize>::v8_Build_b58eb(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_b567f(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<Local<Value>>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_08379(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<Local<Value>>::v8_Build_e1caa(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<f32>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_45c83(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f32>::v8_Build_e40db(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<f32>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<f32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_85b3f(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f32>::v8_Build_e40db(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f32>::v8_Build_e40db(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<f32>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<f32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_936a3(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f32>::v8_Build_e40db(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f32>::v8_Build_e40db(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_954f9(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
        ];
    }
}

impl<const Representation: u8> internal_CFunctionInfoImpl_adf73<Representation> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            10,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_371bf<
        Representation,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<u32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_c64ef(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            8,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_b0deb<
        Representation,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_7c34f(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            7,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_de17d<
        Representation,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<u32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_a685f(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<i32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_8c389(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<i32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_0f3e7(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_d6a8d(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8> internal_CFunctionInfoImpl_eb109<Representation> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            1,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971()];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<isize>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_41f7d(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<isize>::v8_Build_63c59(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_de17d<
        Representation,
        v8_CTypeInfoBuilder_1571b<isize>,
        v8_CTypeInfoBuilder_1571b<isize>,
        v8_CTypeInfoBuilder_1571b<isize>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_85a4f(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<isize>::v8_Build_63c59(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<isize>::v8_Build_63c59(),
            v8_CTypeInfoBuilder_1571b::<isize>::v8_Build_63c59(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_5c539(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<u32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_2cbaf(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<u32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_635b5(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<Local<Value>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_33f29(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Value>>::v8_Build_e1caa(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<Local<Value>>,
        v8_CTypeInfoBuilder_1571b<Local<Value>>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_7ff5b(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Value>>::v8_Build_e1caa(),
            v8_CTypeInfoBuilder_1571b::<Local<Value>>::v8_Build_e1caa(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<usize>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_bb263(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<usize>::v8_Build_b58eb(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_de17d<
        Representation,
        v8_CTypeInfoBuilder_1571b<usize>,
        v8_CTypeInfoBuilder_1571b<usize>,
        v8_CTypeInfoBuilder_1571b<usize>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_14cd5(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<usize>::v8_Build_b58eb(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<usize>::v8_Build_b58eb(),
            v8_CTypeInfoBuilder_1571b::<usize>::v8_Build_b58eb(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_9ddd5(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<*mut rt::c_void>::v8_Build_74b73(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_d77dd(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<*mut rt::c_void>::v8_Build_74b73(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_e612d(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<*mut rt::c_void>::v8_Build_74b73(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*mut rt::c_void>::v8_Build_74b73(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<bool>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_53ddf(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<bool>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_16703(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_de17d<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_5c7e7(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_98037(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*const FastOneByteString>::v8_Build_222b8(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<f64>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_41e55(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<f64>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_eec4b(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<f32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_ae219(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f32>::v8_Build_e40db(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<f32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_93e8b(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f32>::v8_Build_e40db(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<i32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_086e1(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<i32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_1dbe3(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<isize>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_e6115(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<isize>::v8_Build_63c59(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<isize>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_35d21(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<isize>::v8_Build_63c59(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<u32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_de705(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<u32>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_d0dd3(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<usize>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_6202f(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<usize>::v8_Build_b58eb(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<usize>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_ffcc1(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<usize>::v8_Build_b58eb(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_f931f(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_d1323(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_e3e55<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<Local<Value>>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_8be33(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<Local<Value>>::v8_Build_e1caa(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<Local<Value>>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_a2d33(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<Local<Value>>::v8_Build_e1caa(),
        ];
    }
}

impl<const Representation: u8>
    internal_CFunctionInfoImpl_6df77<
        Representation,
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Value>>,
        v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_57849(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            Representation,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Value>>::v8_Build_e1caa(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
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
pub struct v8_CTypeInfoBuilder_1571b<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CTypeInfoBuilder_d30bf<T, const Flags1: u8> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl v8_CTypeInfoBuilder_1571b<bool> {
    #[inline]
    pub unsafe fn v8_Build_72f34() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_bool::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<*const FastOneByteString> {
    #[inline]
    pub unsafe fn v8_Build_222b8() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_FastOneByteString_ref::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<f64> {
    #[inline]
    pub unsafe fn v8_Build_8c481() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_f64::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<f32> {
    #[inline]
    pub unsafe fn v8_Build_e40db() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_f32::Type(), kFlags)
    }
}

impl<const Flags1: u8> v8_CTypeInfoBuilder_d30bf<i32, Flags1> {
    #[inline]
    pub unsafe fn v8_Build_9e149<const N: u8>() -> CTypeInfo {
        let kFlags = N;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_i32::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<i32> {
    #[inline]
    pub unsafe fn v8_Build_b8620() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_i32::Type(), kFlags)
    }
}

impl<const Flags1: u8> v8_CTypeInfoBuilder_d30bf<isize, Flags1> {
    #[inline]
    pub unsafe fn v8_Build_4240f<const N: u8>() -> CTypeInfo {
        let kFlags = N;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_isize::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<isize> {
    #[inline]
    pub unsafe fn v8_Build_63c59() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_isize::Type(), kFlags)
    }
}

impl<const Flags1: u8> v8_CTypeInfoBuilder_d30bf<u32, Flags1> {
    #[inline]
    pub unsafe fn v8_Build_93caf<const N: u8>() -> CTypeInfo {
        let kFlags = N;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_u32::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<u32> {
    #[inline]
    pub unsafe fn v8_Build_a77ac() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_u32::Type(), kFlags)
    }
}

impl<const Flags1: u8> v8_CTypeInfoBuilder_d30bf<usize, Flags1> {
    #[inline]
    pub unsafe fn v8_Build_68463<const N: u8>() -> CTypeInfo {
        let kFlags = N;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_usize::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<usize> {
    #[inline]
    pub unsafe fn v8_Build_b58eb() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_usize::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions> {
    #[inline]
    pub unsafe fn v8_Build_ae4b1() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_FastApiCallbackOptions_ref::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<Local<Object>> {
    #[inline]
    pub unsafe fn v8_Build_e1971() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_Local_Object::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<Local<Value>> {
    #[inline]
    pub unsafe fn v8_Build_e1caa() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_Local_Value::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<*mut rt::c_void> {
    #[inline]
    pub unsafe fn v8_Build_74b73() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_void_ptr::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_1571b<()> {
    #[inline]
    pub unsafe fn v8_Build_60e78() -> CTypeInfo {
        let kFlags = c_type_info_flags::kNone;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_void::Type(), kFlags)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionBuilderWithFunction_fe4b9<RetBuilder, ArgBuilders0, ArgBuilders1> {
    pub fn_: *const rt::c_void,
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

pub type CFunctionBuilderWithFunction_39d8 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionBuilderWithFunction_3e921<RetBuilder, ArgBuilders0, ArgBuilders1> {
    pub fn_: *const rt::c_void,
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

pub type CFunctionBuilderWithFunction_ccfb = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

pub type CFunctionBuilderWithFunction_e1b9 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionBuilderWithFunction_c9619<RetBuilder, ArgBuilders1, ArgBuilders2> {
    pub fn_: *const rt::c_void,
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders1, ArgBuilders2)>,
}

pub type CFunctionBuilderWithFunction_247d = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_d30bf<i32, 2>,
>;

pub type CFunctionBuilderWithFunction_cbf0 = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionBuilderWithFunction_5546 = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_d30bf<isize, 2>,
>;

pub type CFunctionBuilderWithFunction_eb13 = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<isize>,
>;

pub type CFunctionBuilderWithFunction_d515 = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_d30bf<u32, 2>,
>;

pub type CFunctionBuilderWithFunction_d5dc = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionBuilderWithFunction_d03b = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_d30bf<usize, 2>,
>;

pub type CFunctionBuilderWithFunction_1bf2 = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<usize>,
>;

pub type CFunctionBuilderWithFunction_14cc = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionBuilderWithFunction_7ac6 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionBuilderWithFunction_293a = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<bool>,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionBuilderWithFunction_65327<ArgBuilders3> {
    pub fn_: *const rt::c_void,
    pub _of: std::marker::PhantomData<ArgBuilders3>,
}

pub type CFunctionBuilderWithFunction_230c =
    internal_CFunctionBuilderWithFunction_65327<v8_CTypeInfoBuilder_d30bf<i32, 4>>;

pub type CFunctionBuilderWithFunction_c9a9 =
    internal_CFunctionBuilderWithFunction_65327<v8_CTypeInfoBuilder_d30bf<isize, 4>>;

pub type CFunctionBuilderWithFunction_1297 =
    internal_CFunctionBuilderWithFunction_65327<v8_CTypeInfoBuilder_d30bf<u32, 4>>;

pub type CFunctionBuilderWithFunction_0410 =
    internal_CFunctionBuilderWithFunction_65327<v8_CTypeInfoBuilder_d30bf<usize, 4>>;

pub type CFunctionBuilderWithFunction_a13a = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunction_acc2 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionBuilderWithFunction_836c = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionBuilderWithFunction_fa4bd<
    RetBuilder,
    ArgBuilders2,
    ArgBuilders3,
    ArgBuilders4,
    ArgBuilders5,
    ArgBuilders6,
> {
    pub fn_: *const rt::c_void,
    pub _of:
        std::marker::PhantomData<(RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6)>,
}

pub type CFunctionBuilderWithFunction_f287 = internal_CFunctionBuilderWithFunction_fa4bd<
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CFunctionBuilderWithFunction_4a275<
    RetBuilder,
    ArgBuilders2,
    ArgBuilders3,
    ArgBuilders4,
    ArgBuilders5,
    ArgBuilders6,
> {
    pub fn_: *const rt::c_void,
    pub _of:
        std::marker::PhantomData<(RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6)>,
}

pub type CFunctionBuilderWithFunction_41ce = internal_CFunctionBuilderWithFunction_4a275<
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionBuilderWithFunction_f555 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
>;

pub type CFunctionBuilderWithFunction_cdb0 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<f64>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionBuilderWithFunction_78be = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunction_4a4c = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionBuilderWithFunction_52fa = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<f32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionBuilderWithFunction_66de = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunction_00e1 = internal_CFunctionBuilderWithFunction_4a275<
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_d30bf<i32, 2>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_d30bf<u32, 2>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunction_61ba = internal_CFunctionBuilderWithFunction_4a275<
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_d30bf<i32, 2>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunction_241f = internal_CFunctionBuilderWithFunction_fa4bd<
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionBuilderWithFunction_3e84 = internal_CFunctionBuilderWithFunction_4a275<
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunction_f38c = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionBuilderWithFunction_b08e = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionBuilderWithFunction_39f7 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionBuilderWithFunction_2c1f = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<i32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunction_5a8a = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunction_d59b = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<isize>,
    v8_CTypeInfoBuilder_1571b<isize>,
>;

pub type CFunctionBuilderWithFunction_609b = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunction_cc32 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionBuilderWithFunction_76a3 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionBuilderWithFunction_13b1 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunction_9f96 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<u32>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionBuilderWithFunction_25ee = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunction_7f96 = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<usize>,
    v8_CTypeInfoBuilder_1571b<usize>,
>;

pub type CFunctionBuilderWithFunction_66ea = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunction_d4c0 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunction_4d84 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut rt::c_void>,
>;

pub type CFunctionBuilderWithFunction_4403 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

pub type CFunctionBuilderWithFunction_aeb8 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<bool>,
>;

pub type CFunctionBuilderWithFunction_75c6 = internal_CFunctionBuilderWithFunction_c9619<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
>;

pub type CFunctionBuilderWithFunction_e7d2 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunction_48db = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_d30bf<f64, 8>,
>;

pub type CFunctionBuilderWithFunction_d2c8 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionBuilderWithFunction_0aad = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f64>,
>;

pub type CFunctionBuilderWithFunction_06cc = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_d30bf<f32, 8>,
>;

pub type CFunctionBuilderWithFunction_3f67 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionBuilderWithFunction_87c0 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<f32>,
>;

pub type CFunctionBuilderWithFunction_7fca = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionBuilderWithFunction_37f1 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<i32>,
>;

pub type CFunctionBuilderWithFunction_a741 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<isize>,
>;

pub type CFunctionBuilderWithFunction_e6dc = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<isize>,
>;

pub type CFunctionBuilderWithFunction_acdc = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionBuilderWithFunction_752b = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<u32>,
>;

pub type CFunctionBuilderWithFunction_3fc4 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<usize>,
>;

pub type CFunctionBuilderWithFunction_3983 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<usize>,
>;

pub type CFunctionBuilderWithFunction_f892 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunction_7d8b = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
>;

pub type CFunctionBuilderWithFunction_5d84 = internal_CFunctionBuilderWithFunction_fe4b9<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionBuilderWithFunction_4afe = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Object>>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
>;

pub type CFunctionBuilderWithFunction_8bb3 = internal_CFunctionBuilderWithFunction_3e921<
    v8_CTypeInfoBuilder_1571b<()>,
    v8_CTypeInfoBuilder_1571b<Local<Value>>,
    v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
>;

impl<T: Copy, U: Copy, ArgBuilders1: Copy>
    internal_CFunctionBuilderWithFunction_fe4b9<
        v8_CTypeInfoBuilder_1571b<T>,
        v8_CTypeInfoBuilder_1571b<Local<U>>,
        ArgBuilders1,
    >
{
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<T: Copy, U: Copy, V: Copy>
    internal_CFunctionBuilderWithFunction_3e921<
        v8_CTypeInfoBuilder_1571b<T>,
        v8_CTypeInfoBuilder_1571b<Local<U>>,
        v8_CTypeInfoBuilder_1571b<V>,
    >
{
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<T: Copy, U: Copy, ArgBuilders2: Copy>
    internal_CFunctionBuilderWithFunction_c9619<
        v8_CTypeInfoBuilder_1571b<T>,
        v8_CTypeInfoBuilder_1571b<U>,
        ArgBuilders2,
    >
{
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<ArgBuilders3: Copy> internal_CFunctionBuilderWithFunction_65327<ArgBuilders3> {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    internal_CFunctionBuilderWithFunction_fa4bd<
        v8_CTypeInfoBuilder_1571b<T>,
        v8_CTypeInfoBuilder_1571b<U>,
        v8_CTypeInfoBuilder_1571b<V>,
        v8_CTypeInfoBuilder_1571b<W>,
        v8_CTypeInfoBuilder_1571b<X>,
        v8_CTypeInfoBuilder_1571b<Y>,
    >
{
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<T: Copy, U: Copy, ArgBuilders3: Copy, V: Copy, ArgBuilders5: Copy, W: Copy>
    internal_CFunctionBuilderWithFunction_4a275<
        v8_CTypeInfoBuilder_1571b<T>,
        v8_CTypeInfoBuilder_1571b<U>,
        ArgBuilders3,
        v8_CTypeInfoBuilder_1571b<V>,
        ArgBuilders5,
        v8_CTypeInfoBuilder_1571b<W>,
    >
{
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<T: Copy>
    internal_CFunctionBuilderWithFunction_c9619<
        v8_CTypeInfoBuilder_1571b<bool>,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_1571b<T>,
    >
{
    #[inline]
    pub unsafe fn Arg(
        this: *mut Self,
    ) -> internal_CFunctionBuilderWithFunction_c9619<
        v8_CTypeInfoBuilder_1571b<bool>,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_d30bf<T, 2>,
    > {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl(this, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
    }

    /// Return a copy of the CFunctionBuilder, but merges the Flags on
    /// ArgBuilder index N with the new Flags passed in the template parameter
    /// pack.
    #[inline]
    pub unsafe fn ArgImpl(
        this: *mut Self,
        p1: __Cr_integer_sequence_6d1a1<usize>,
    ) -> internal_CFunctionBuilderWithFunction_c9619<
        v8_CTypeInfoBuilder_1571b<bool>,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_d30bf<T, 2>,
    > {
        internal_CFunctionBuilderWithFunction_c9619::<
            v8_CTypeInfoBuilder_1571b<bool>,
            v8_CTypeInfoBuilder_1571b<f64>,
            v8_CTypeInfoBuilder_d30bf<T, 2>,
        >::new((*this).fn_)
    }
}

impl<T: Copy> internal_CFunctionBuilderWithFunction_65327<v8_CTypeInfoBuilder_1571b<T>> {
    #[inline]
    pub unsafe fn Arg(this: *mut Self) -> internal_CFunctionBuilderWithFunction_65327<v8_CTypeInfoBuilder_d30bf<T, 4>> {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl(this, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
    }

    #[inline]
    pub unsafe fn ArgImpl(
        this: *mut Self,
        p1: __Cr_integer_sequence_092f5<usize>,
    ) -> internal_CFunctionBuilderWithFunction_65327<v8_CTypeInfoBuilder_d30bf<T, 4>> {
        internal_CFunctionBuilderWithFunction_65327::<v8_CTypeInfoBuilder_d30bf<T, 4>>::new((*this).fn_)
    }
}

impl<ArgBuilders3: Copy>
    internal_CFunctionBuilderWithFunction_4a275<
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<i32>,
        ArgBuilders3,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<u32>,
        v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
    >
{
    #[inline]
    pub unsafe fn Arg<T: Copy>(
        this: *mut Self,
    ) -> internal_CFunctionBuilderWithFunction_4a275<
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_d30bf<i32, 2>,
        v8_CTypeInfoBuilder_1571b<u32>,
        T,
        v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
    > {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl::<T>(this, rt::zeroed!(__Cr_integer_sequence_67d9b<usize>))
    }

    #[inline]
    pub unsafe fn ArgImpl<T: Copy>(
        this: *mut Self,
        p1: __Cr_integer_sequence_67d9b<usize>,
    ) -> internal_CFunctionBuilderWithFunction_4a275<
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_1571b<i32>,
        v8_CTypeInfoBuilder_d30bf<i32, 2>,
        v8_CTypeInfoBuilder_1571b<u32>,
        T,
        v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
    > {
        internal_CFunctionBuilderWithFunction_4a275::<
            v8_CTypeInfoBuilder_1571b<i32>,
            v8_CTypeInfoBuilder_1571b<i32>,
            v8_CTypeInfoBuilder_d30bf<i32, 2>,
            v8_CTypeInfoBuilder_1571b<u32>,
            T,
            v8_CTypeInfoBuilder_1571b<*mut FastApiCallbackOptions>,
        >::new((*this).fn_)
    }
}

impl<T: Copy>
    internal_CFunctionBuilderWithFunction_fe4b9<
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<T>,
    >
{
    #[inline]
    pub unsafe fn Arg(
        this: *mut Self,
    ) -> internal_CFunctionBuilderWithFunction_fe4b9<
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_d30bf<T, 8>,
    > {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl(this, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline]
    pub unsafe fn ArgImpl(
        this: *mut Self,
        p1: __Cr_integer_sequence_b668b<usize>,
    ) -> internal_CFunctionBuilderWithFunction_fe4b9<
        v8_CTypeInfoBuilder_1571b<()>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_d30bf<T, 8>,
    > {
        internal_CFunctionBuilderWithFunction_fe4b9::<
            v8_CTypeInfoBuilder_1571b<()>,
            v8_CTypeInfoBuilder_1571b<Local<Object>>,
            v8_CTypeInfoBuilder_d30bf<T, 8>,
        >::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_7fca {
    #[inline]
    pub unsafe fn internal_Build_1_693_b7fb1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7fca_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_ae6c::internal_ctor_086e1(CFunctionBuilderWithFunction_7fca_Build_1_instance.p());
            CFunctionBuilderWithFunction_7fca_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7fca_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_12297(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7fca_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_cd2d::internal_ctor_086e1(CFunctionBuilderWithFunction_7fca_Build_0_instance.p());
            CFunctionBuilderWithFunction_7fca_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7fca_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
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
    pub unsafe fn internal_Fn__fn_737_f2adb<T: Copy, R: Copy, U: Copy, Args1: Copy>(
        this: *mut Self,
        fn_: Option<T>,
    ) -> internal_CFunctionBuilderWithFunction_fe4b9<
        v8_CTypeInfoBuilder_1571b<R>,
        v8_CTypeInfoBuilder_1571b<Local<U>>,
        v8_CTypeInfoBuilder_1571b<Args1>,
    > {
        internal_CFunctionBuilderWithFunction_fe4b9::<
            v8_CTypeInfoBuilder_1571b<R>,
            v8_CTypeInfoBuilder_1571b<Local<U>>,
            v8_CTypeInfoBuilder_1571b<Args1>,
        >::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn internal_Fn__fn_737_e8453<T: Copy, R: Copy, U: Copy, Args1: Copy>(
        this: *mut Self,
        fn_: Option<T>,
    ) -> internal_CFunctionBuilderWithFunction_3e921<
        v8_CTypeInfoBuilder_1571b<R>,
        v8_CTypeInfoBuilder_1571b<Local<U>>,
        v8_CTypeInfoBuilder_1571b<Args1>,
    > {
        internal_CFunctionBuilderWithFunction_3e921::<
            v8_CTypeInfoBuilder_1571b<R>,
            v8_CTypeInfoBuilder_1571b<Local<U>>,
            v8_CTypeInfoBuilder_1571b<Args1>,
        >::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn internal_Fn__fn_737_7d34d<Args2: Copy>(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f64, Args2, *mut FastApiCallbackOptions) -> bool>,
    ) -> internal_CFunctionBuilderWithFunction_c9619<
        v8_CTypeInfoBuilder_1571b<bool>,
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_1571b<Args2>,
    > {
        internal_CFunctionBuilderWithFunction_c9619::<
            v8_CTypeInfoBuilder_1571b<bool>,
            v8_CTypeInfoBuilder_1571b<f64>,
            v8_CTypeInfoBuilder_1571b<Args2>,
        >::new(rt::fn_address_with(fn_, rt::Signature::new(4, 0b10, false)) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn internal_Fn__fn_737_4980f<T: Copy, R: Copy, Args1: Copy, Args2: Copy>(
        this: *mut Self,
        fn_: Option<T>,
    ) -> internal_CFunctionBuilderWithFunction_c9619<
        v8_CTypeInfoBuilder_1571b<R>,
        v8_CTypeInfoBuilder_1571b<Args1>,
        v8_CTypeInfoBuilder_1571b<Args2>,
    > {
        internal_CFunctionBuilderWithFunction_c9619::<
            v8_CTypeInfoBuilder_1571b<R>,
            v8_CTypeInfoBuilder_1571b<Args1>,
            v8_CTypeInfoBuilder_1571b<Args2>,
        >::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn internal_Fn__fn_737_3b4e1<Args3: Copy>(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, bool, f64, Args3, *mut FastApiCallbackOptions) -> f64>,
    ) -> internal_CFunctionBuilderWithFunction_65327<v8_CTypeInfoBuilder_1571b<Args3>> {
        internal_CFunctionBuilderWithFunction_65327::<v8_CTypeInfoBuilder_1571b<Args3>>::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(5, 0b100, true),
        )
            as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn internal_Fn__fn_737_e1367<R: Copy>(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> R>,
    ) -> internal_CFunctionBuilderWithFunction_3e921<
        v8_CTypeInfoBuilder_1571b<R>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
    > {
        internal_CFunctionBuilderWithFunction_3e921::<
            v8_CTypeInfoBuilder_1571b<R>,
            v8_CTypeInfoBuilder_1571b<Local<Object>>,
            v8_CTypeInfoBuilder_1571b<*const FastOneByteString>,
        >::new(rt::fn_address_with(fn_, rt::Signature::new(2, 0, true)) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn internal_Fn__fn_737_ab455<T: Copy, R: Copy, Args1: Copy, const N: bool>(
        this: *mut Self,
        fn_: Option<T>,
    ) -> internal_CFunctionBuilderWithFunction_fe4b9<
        v8_CTypeInfoBuilder_1571b<R>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<Args1>,
    > {
        internal_CFunctionBuilderWithFunction_fe4b9::<
            v8_CTypeInfoBuilder_1571b<R>,
            v8_CTypeInfoBuilder_1571b<Local<Object>>,
            v8_CTypeInfoBuilder_1571b<Args1>,
        >::new(rt::fn_address_with(fn_, rt::Signature::new(3, 0b10, N)) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn internal_Fn__fn_737_fd319<T: Copy, R: Copy, Args1: Copy, const N: bool>(
        this: *mut Self,
        fn_: Option<T>,
    ) -> internal_CFunctionBuilderWithFunction_3e921<
        v8_CTypeInfoBuilder_1571b<R>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<Args1>,
    > {
        internal_CFunctionBuilderWithFunction_3e921::<
            v8_CTypeInfoBuilder_1571b<R>,
            v8_CTypeInfoBuilder_1571b<Local<Object>>,
            v8_CTypeInfoBuilder_1571b<Args1>,
        >::new(rt::fn_address_with(fn_, rt::Signature::new(2, 0b10, N)) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn internal_Fn__fn_737_da717<T: Copy>(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> internal_CFunctionBuilderWithFunction_fe4b9<
        v8_CTypeInfoBuilder_1571b<f64>,
        v8_CTypeInfoBuilder_1571b<Local<Object>>,
        v8_CTypeInfoBuilder_1571b<Local<T>>,
    > {
        internal_CFunctionBuilderWithFunction_fe4b9::<
            v8_CTypeInfoBuilder_1571b<f64>,
            v8_CTypeInfoBuilder_1571b<Local<Object>>,
            v8_CTypeInfoBuilder_1571b<Local<T>>,
        >::new(rt::fn_address_with(fn_, rt::Signature::new(3, 0, true)) as *const rt::c_void)
    }
}

impl v8_CFunction_ArgUnwrap_fn_4765e {
    pub unsafe fn v8_Make_fn_Int64Representation_7bb0d(
        func: Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_7fca::internal_Build_0_693_12297(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, i32, *mut FastApiCallbackOptions),
                    (),
                    Object,
                    i32,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_7fca::internal_Build_1_693_b7fb1(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, i32, *mut FastApiCallbackOptions),
                (),
                Object,
                i32,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

pub const kFastAPIPointerTag: u16 = 40 - 1;
