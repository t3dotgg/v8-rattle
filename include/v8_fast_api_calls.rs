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
use crate::lib::utility::{IntegerSequence0_2, IntegerSequence0_2_2, integer_sequence_2, integer_sequence_3};
#[cfg(feature = "shell")]
use crate::src::d8::copies::include::v8_fast_api_calls;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfo {
    pub type_: CTypeInfoType,
    pub flags: CTypeInfoFlags,
}

pub type CTypeInfoType = u8;
pub mod c_type_info_type {
    pub const VOID: u8 = 0;
    pub const BOOL: u8 = 1;
    pub const UINT8: u8 = 2;
    pub const INT32: u8 = 3;
    pub const UINT32: u8 = 4;
    pub const INT64: u8 = 5;
    pub const UINT64: u8 = 6;
    pub const FLOAT32: u8 = 7;
    pub const FLOAT64: u8 = 8;
    pub const POINTER: u8 = 9;
    pub const V8_VALUE: u8 = 10;
    pub const SEQ_ONE_BYTE_STRING: u8 = 11;
    /// This will be deprecated once all users have
    /// migrated from v8::ApiObject to v8::Local<v8::Value>.
    pub const API_OBJECT: u8 = 12;
    /// This is added to enable untyped representation of fast
    /// call arguments for test purposes. It can represent any of
    /// the other types stored in the same memory as a union
    /// (see AnyCType declared below). This allows for
    /// uniform passing of arguments w.r.t. their location
    /// (in a register or on the stack), independent of their
    /// actual type. It's currently used by the arm64 simulator
    /// and can be added to the other simulators as well when fast
    /// calls having both GP and FP params need to be supported.
    pub const ANY: u8 = 13;
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CTypeInfoFlags {
    None = 0,
    /// Must be an ArrayBuffer or TypedArray
    AllowSharedBit = 1 << 0,
    /// T must be integral
    EnforceRangeBit = 1 << 1,
    /// T must be integral
    ClampBit = 1 << 2,
    /// T must be float or double
    IsRestrictedBit = 1 << 3,
}

impl CTypeInfo {
    /// CALLBACK_OPTIONS_TYPE is not part of the Type enum
    /// because it is only used internally. Use value 255 that is larger
    /// than any valid Type enum.
    pub const CALLBACK_OPTIONS_TYPE: CTypeInfoType = 255;
}

impl CTypeInfoFlags {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn flags(number: u8) -> Self {
        if !matches!(number, 0..=2 | 4 | 8) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CTypeInfo {
    #[inline]
    pub unsafe fn new(type_: CTypeInfoType, flags: CTypeInfoFlags) -> Self { Self { type_, flags } }

    #[inline]
    pub unsafe fn get_type(self) -> CTypeInfoType { self.type_ }

    #[inline]
    pub unsafe fn get_flags(self) -> CTypeInfoFlags { self.flags }

    #[inline]
    pub unsafe fn is_floating_point_type(type_: CTypeInfoType) -> bool {
        type_ == c_type_info_type::FLOAT32 || type_ == c_type_info_type::FLOAT64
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
    pub return_info: CTypeInfo,
    pub repr: Int64Representation,
    pub arg_count: u32,
    pub arg_info: *const CTypeInfo,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Int64Representation {
    /// Use numbers to represent 64 bit integers.
    Number = 0,
    /// Use BigInts to represent 64 bit integers.
    BigInt = 1,
}

impl Int64Representation {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn int64_representation(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CFunctionInfo {
    #[inline]
    pub unsafe fn return_info(this: *const Self) -> *const CTypeInfo { &raw const (*this).return_info }

    /// The argument count, not including the v8::FastApiCallbackOptions
    /// if present.
    #[inline]
    pub unsafe fn argument_count(self) -> u32 {
        if self.has_options() { self.arg_count.wrapping_sub(1) } else { self.arg_count }
    }

    #[inline]
    pub unsafe fn get_int64_representation(self) -> Int64Representation { self.repr }

    #[inline]
    pub unsafe fn has_options(self) -> bool {
        // The options arg is always the last one.
        self.arg_count > 0
            && (*self.arg_info.offset(self.arg_count.wrapping_sub(1) as isize)).get_type()
                == CTypeInfo::CALLBACK_OPTIONS_TYPE
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunction {
    pub address: *const rt::c_void,
    pub type_info: *const CFunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionArgUnwrap<F> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<F>,
}

impl CFunction {
    #[inline]
    pub unsafe fn return_info(self) -> *const CTypeInfo { CFunctionInfo::return_info(self.type_info) }

    #[inline]
    pub unsafe fn argument_info(self, index: u32) -> *const CTypeInfo {
        CFunctionInfo::argument_info(self.type_info, index)
    }

    #[inline]
    pub unsafe fn argument_count(self) -> u32 { (*self.type_info).argument_count() }

    #[inline]
    pub unsafe fn get_address(self) -> *const rt::c_void { self.address }

    #[inline]
    pub unsafe fn get_type_info(self) -> *const CFunctionInfo { self.type_info }

    #[inline]
    pub unsafe fn make<T: Copy, U: Copy>(func: Option<T>, int64_rep: Int64Representation) -> Self
    where
        U: Build_2 + New + Build,
    {
        let result = CFunctionArgUnwrap::<Option<T>>::make::<U>(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn make_2<T: Copy, U: Copy, V: Copy, const N: bool>(
        func: Option<T>,
        int64_rep: Int64Representation,
    ) -> Self
    where
        CFunctionBuilderWithFunction<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<V>>:
            Build_5 + Build_4,
        CFunctionBuilder: Fn_2<T, U, V, N>,
    {
        let result = CFunctionArgUnwrap::<Option<T>>::make_int64_representation::<U, V, N>(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn make_3<T: Copy, U: Copy, V: Copy, const N: bool>(
        func: Option<T>,
        int64_rep: Int64Representation,
    ) -> Self
    where
        CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<V>>:
            Build_7 + Build_6,
        CFunctionBuilder: Fn<T, U, V, N>,
    {
        let result = CFunctionArgUnwrap::<Option<T>>::make_int64_representation_2::<U, V, N>(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn make_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        func: Option<unsafe fn(usize, i32, T, U, V, W, X) -> Y>,
        int64_rep: Int64Representation,
    ) -> Self
    where
        CFunctionBuilderWithFunctionCTypeInfoBuilder<
            CTypeInfoBuilder<Y>,
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<W>,
            CTypeInfoBuilder<X>,
        >: Build_11 + Build_10,
        CFunctionBuilder: Fn_4<T, U, V, W, X, Y>,
    {
        let result =
            CFunctionArgUnwrap::<Option<unsafe fn(usize, i32, T, U, V, W, X) -> Y>>::make_int64_representation_3(
                func, int64_rep,
            );
        result
    }

    #[inline]
    pub unsafe fn make_5<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        func: Option<unsafe fn(usize, i32, T, U, V, W, X, *mut FastApiCallbackOptions) -> Y>,
        int64_rep: Int64Representation,
    ) -> Self
    where
        CFunctionBuilderWithFunctionCTypeInfoBuilderFastApiCallbackOptions<
            CTypeInfoBuilder<Y>,
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<W>,
            CTypeInfoBuilder<X>,
        >: Build_9 + Build_8,
        CFunctionBuilder: Fn_3<T, U, V, W, X, Y>,
    {
        let result = CFunctionArgUnwrap::<Option<unsafe fn(usize, i32, T, U, V, W, X, *mut FastApiCallbackOptions) -> Y>>::make_int64_representation_4(func, int64_rep);
        result
    }
}

pub type CFunctionArgUnwrap_2 = CFunctionArgUnwrap<Option<unsafe fn(usize, bool) -> bool>>;

pub type CFunctionArgUnwrap_3 = CFunctionArgUnwrap<Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool>>;

pub type CFunctionArgUnwrap_4 = CFunctionArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> bool>>;

pub type CFunctionArgUnwrap_5 = CFunctionArgUnwrap<Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool>>;

pub type CFunctionArgUnwrap_6 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool>>;

pub type CFunctionArgUnwrap_7 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool>>;

pub type CFunctionArgUnwrap_8 = CFunctionArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> f64>>;

pub type CFunctionArgUnwrap_9 = CFunctionArgUnwrap<Option<unsafe fn(usize, f64) -> f64>>;

pub type CFunctionArgUnwrap_10 = CFunctionArgUnwrap<Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> f64>>;

pub type CFunctionArgUnwrap_11 = CFunctionArgUnwrap<Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>>;

pub type CFunctionArgUnwrap_12 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>>;

pub type CFunctionArgUnwrap_13 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>>;

pub type CFunctionArgUnwrap_14 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>>;

pub type CFunctionArgUnwrap_15 = CFunctionArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> f32>>;

pub type CFunctionArgUnwrap_16 = CFunctionArgUnwrap<Option<unsafe fn(usize, f32) -> f32>>;

pub type CFunctionArgUnwrap_17 = CFunctionArgUnwrap<Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> f32>>;

pub type CFunctionArgUnwrap_18 = CFunctionArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> i32>>;

pub type CFunctionArgUnwrap_19 = CFunctionArgUnwrap<Option<unsafe fn(usize, i32) -> i32>>;

pub type CFunctionArgUnwrap_20 = CFunctionArgUnwrap<
    Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
>;

pub type CFunctionArgUnwrap_21 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>>;

pub type CFunctionArgUnwrap_22 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>>;

pub type CFunctionArgUnwrap_23 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32>>;

pub type CFunctionArgUnwrap_24 = CFunctionArgUnwrap<Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32>>;

pub type CFunctionArgUnwrap_25 = CFunctionArgUnwrap<Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> i32>>;

pub type CFunctionArgUnwrap_26 = CFunctionArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> isize>>;

pub type CFunctionArgUnwrap_27 = CFunctionArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> u32>>;

pub type CFunctionArgUnwrap_28 = CFunctionArgUnwrap<Option<unsafe fn(usize, u32) -> u32>>;

pub type CFunctionArgUnwrap_29 = CFunctionArgUnwrap<Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32>>;

pub type CFunctionArgUnwrap_30 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32>>;

pub type CFunctionArgUnwrap_31 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32>>;

pub type CFunctionArgUnwrap_32 = CFunctionArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> usize>>;

pub type CFunctionArgUnwrap_33 = CFunctionArgUnwrap<Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions)>>;

pub type CFunctionArgUnwrap_34 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions)>>;

pub type CFunctionArgUnwrap_35 = CFunctionArgUnwrap<Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions)>>;

pub type CFunctionArgUnwrap_36 = CFunctionArgUnwrap<Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions)>>;

pub type CFunctionArgUnwrap_37 = CFunctionArgUnwrap<Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions)>>;

pub type CFunctionArgUnwrap_38 = CFunctionArgUnwrap<Option<unsafe fn(usize, isize, *mut FastApiCallbackOptions)>>;

pub type CFunctionArgUnwrap_39 = CFunctionArgUnwrap<Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions)>>;

pub type CFunctionArgUnwrap_40 = CFunctionArgUnwrap<Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>>;

pub type CFunctionArgUnwrap_41 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void>>;

pub type CFunctionArgUnwrap_42 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void>>;

pub type CFunctionArgUnwrap_43 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void>>;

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
    pub data: Local<Data>,
}

impl FastApiCallbackOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { isolate: std::ptr::null_mut::<Isolate>(), data: Local::<Data>::new() } }

    /// *
    /// Creates a new instance of FastApiCallbackOptions for testing purpose.  The
    /// returned instance may be filled with mock data.
    #[inline]
    pub unsafe fn create_for_testing(isolate: *mut Isolate) -> Self { Self::new() }

    /// *
    /// The `data` passed to the FunctionTemplate constructor as `v8::Data`.
    #[inline(always)]
    pub unsafe fn data_v2(self) -> Local<Data> { self.data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplLocal<const REPRESENTATION: u8, RetBuilder, ArgBuilders0, ArgBuilders1> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 3],
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

pub type CFunctionInfoImplObjectBoolBigInt = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl<const REPRESENTATION: u8, RetBuilder, ArgBuilders0, ArgBuilders1> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 2],
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

pub type CFunctionInfoImplBoolBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplFastOneByteStringBoolBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplObjectU32Bool = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplObjectValueBool = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplObject<const REPRESENTATION: u8, RetBuilder, ArgBuilders1, ArgBuilders2> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 4],
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders1, ArgBuilders2)>,
}

pub type CFunctionInfoImplBoolVoidBigInt = CFunctionInfoImplObject<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<*mut rt::c_void>,
>;

pub type CFunctionInfoImplFastOneByteStringF64BigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplObjectF64BigInt = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplF64BigIntF64 = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplCTypeInfoBuilderFastApiCallbackOptions<
    const REPRESENTATION: u8,
    RetBuilder,
    ArgBuilders2,
    ArgBuilders3,
    ArgBuilders4,
    ArgBuilders5,
    ArgBuilders6,
> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 8],
    pub _of:
        std::marker::PhantomData<(RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6)>,
}

pub type CFunctionInfoImplF32CTypeInfoBuilderBigIntFastApiCallbackOptions =
    CFunctionInfoImplCTypeInfoBuilderFastApiCallbackOptions<
        { Int64Representation::BigInt as u8 },
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<isize>,
        CTypeInfoBuilder<usize>,
        CTypeInfoBuilder<f32>,
        CTypeInfoBuilder<f64>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplCTypeInfoBuilder<
    const REPRESENTATION: u8,
    RetBuilder,
    ArgBuilders2,
    ArgBuilders3,
    ArgBuilders4,
    ArgBuilders5,
    ArgBuilders6,
> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 7],
    pub _of:
        std::marker::PhantomData<(RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6)>,
}

pub type CFunctionInfoImplF32CTypeInfoBuilderBigInt = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<f64>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplFastApiCallbackOptionsRefCTypeInfoBuilder<const REPRESENTATION: u8> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 6],
}

pub type CFunctionInfoImplObjectObjectBigInt = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionInfoImplObjectValueF64 = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplFastOneByteStringF32BigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplObjectF32BigInt = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplF32BigIntF32 = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplFastOneByteStringI32BigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplU32CTypeInfoBuilderU32<const REPRESENTATION: u8> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 10],
}

pub type CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsBigInt =
    CFunctionInfoImplCTypeInfoBuilderFastApiCallbackOptions<
        { Int64Representation::BigInt as u8 },
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<u32>,
    >;

pub type CFunctionInfoImplU32CTypeInfoBuilderBigInt = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImplI32FastApiCallbackOptionsBigInt = CFunctionInfoImplObject<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplObjectI32BigInt = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplI32I32BigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsRefI32BigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplObject_2<const REPRESENTATION: u8> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 1],
}

pub type CFunctionInfoImplFastOneByteStringIsizeBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplIsizeBigIntIsize = CFunctionInfoImplObject<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplFastOneByteStringU32BigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplObjectU32U32 = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplU32BigIntU32 = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplValueFastOneByteStringBigInt = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplValueValueBigInt = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplFastOneByteStringUsizeBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplUsizeBigIntUsize = CFunctionInfoImplObject<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplFastOneByteStringVoidPtrCTypeInfoBuilderBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilderBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImplObjectVoidBigInt = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut rt::c_void>,
>;

pub type CFunctionInfoImplObjectBoolBigInt_2 = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplBoolBigInt_2 = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplVoidBigInt = CFunctionInfoImplObject<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<*const FastOneByteString>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionInfoImplFastOneByteStringVoidCTypeInfoBuilderBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplObjectF64BigInt_2 = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplF64BigIntVoid = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplObjectF32BigInt_2 = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplF32BigIntVoid = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplObjectI32BigInt_2 = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplI32VoidBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplObjectIsizeBigInt = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplIsizeBigIntVoid = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplObjectU32Void = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplU32BigIntVoid = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplObjectUsizeBigInt = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplUsizeBigIntVoid = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImplObjectObjectBigInt_2 = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionInfoImplObjectValueVoid = CFunctionInfoImplLocal<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplValueObjectBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderBigInt_2 = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImplObjectBoolNumber = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplBoolNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplFastOneByteStringBoolNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplBoolI32 = CFunctionInfoImplObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<i32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
>;

pub type CFunctionInfoImplBoolIsize = CFunctionInfoImplObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<isize, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
>;

pub type CFunctionInfoImplBoolU32 = CFunctionInfoImplObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<u32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
>;

pub type CFunctionInfoImplBoolUsize = CFunctionInfoImplObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<usize, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
>;

pub type CFunctionInfoImplObjectU32Bool_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplObjectValueBool_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplBoolVoidNumber = CFunctionInfoImplObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<*mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplCTypeInfoBuilder_2<ArgBuilders3> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 5],
    pub _of: std::marker::PhantomData<ArgBuilders3>,
}

pub type CFunctionInfoImplI32 =
    CFunctionInfoImplCTypeInfoBuilder_2<CTypeInfoBuilderNone<i32, { CTypeInfoFlags::ClampBit as u8 }>>;

pub type CFunctionInfoImplIsize =
    CFunctionInfoImplCTypeInfoBuilder_2<CTypeInfoBuilderNone<isize, { CTypeInfoFlags::ClampBit as u8 }>>;

pub type CFunctionInfoImplU32 =
    CFunctionInfoImplCTypeInfoBuilder_2<CTypeInfoBuilderNone<u32, { CTypeInfoFlags::ClampBit as u8 }>>;

pub type CFunctionInfoImplUsize =
    CFunctionInfoImplCTypeInfoBuilder_2<CTypeInfoBuilderNone<usize, { CTypeInfoFlags::ClampBit as u8 }>>;

pub type CFunctionInfoImplFastOneByteStringF64Number = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplObjectF64Number = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplF64NumberF64 = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplF32CTypeInfoBuilderNumberFastApiCallbackOptions =
    CFunctionInfoImplCTypeInfoBuilderFastApiCallbackOptions<
        { Int64Representation::Number as u8 },
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<isize>,
        CTypeInfoBuilder<usize>,
        CTypeInfoBuilder<f32>,
        CTypeInfoBuilder<f64>,
    >;

pub type CFunctionInfoImplF32CTypeInfoBuilderNumber = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplObjectObjectNumber = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionInfoImplObjectValueF64_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplFastOneByteStringF32Number = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplObjectF32Number = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplF32NumberF32 = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplFastOneByteStringI32Number = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplU32CTypeInfoBuilderNone = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilderNone<i32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilderNone<u32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsNumber =
    CFunctionInfoImplCTypeInfoBuilderFastApiCallbackOptions<
        { Int64Representation::Number as u8 },
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<u32>,
    >;

pub type CFunctionInfoImplU32CTypeInfoBuilderNumber = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImplI32FastApiCallbackOptionsNumber = CFunctionInfoImplObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplObjectI32Number = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplI32I32Number = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsRefI32Number = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImplFastOneByteStringIsizeNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplIsizeNumberIsize = CFunctionInfoImplObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplFastOneByteStringU32Number = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplObjectU32U32_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplU32NumberU32 = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplValueFastOneByteStringNumber = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplValueValueNumber = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplFastOneByteStringUsizeNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplUsizeNumberUsize = CFunctionInfoImplObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplFastOneByteStringVoidPtrCTypeInfoBuilderNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilderNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImplObjectVoidNumber = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut rt::c_void>,
>;

pub type CFunctionInfoImplObjectBoolNumber_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplBoolNumber_2 = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplVoidNumber = CFunctionInfoImplObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<*const FastOneByteString>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionInfoImplFastOneByteStringVoidCTypeInfoBuilderNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionInfoImplObjectF64Number_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilderNone<f64, { CTypeInfoFlags::IsRestrictedBit as u8 }>,
>;

pub type CFunctionInfoImplObjectF64Number_3 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplF64NumberVoid = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplObjectF32Number_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilderNone<f32, { CTypeInfoFlags::IsRestrictedBit as u8 }>,
>;

pub type CFunctionInfoImplObjectF32Number_3 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplF32NumberVoid = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplObjectI32Number_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplI32VoidNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplObjectIsizeNumber = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplIsizeNumberVoid = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplObjectU32Void_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplU32NumberVoid = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplObjectUsizeNumber = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplUsizeNumberVoid = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionInfoImplObjectObjectNumber_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionInfoImplObjectValueVoid_2 = CFunctionInfoImplLocal<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplValueObjectNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsRefVoidCTypeInfoBuilderNumber_2 = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

impl<const REPRESENTATION: u8, T: Copy, U: Copy, ArgBuilders1: Copy>
    CFunctionInfoImplLocal<REPRESENTATION, CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, ArgBuilders1>
{
    #[inline]
    pub unsafe fn construct<V: Copy, W: Copy, X: Copy>(this: *mut Self)
    where
        V: Type,
        W: Type,
        ArgBuilders1: Build_3<X>,
    {
        CFunctionInfo::construct(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder::<T>::build::<V>(),
            3,
            &raw const (*this).arg_info_storage as *const CTypeInfo,
            Int64Representation::int64_representation(REPRESENTATION),
        );
        (*this).arg_info_storage = [
            CTypeInfoBuilder::<Local<U>>::build::<W>(),
            <ArgBuilders1 as Build_3<X>>::build(),
            CTypeInfoBuilder::<*mut FastApiCallbackOptions>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

impl<const REPRESENTATION: u8, T: Copy, U: Copy, V: Copy>
    CFunctionInfoImpl<REPRESENTATION, CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, CTypeInfoBuilder<V>>
{
    #[inline]
    pub unsafe fn construct<W: Copy, X: Copy, Y: Copy>(this: *mut Self)
    where
        W: Type,
        X: Type,
        Y: Type,
    {
        CFunctionInfo::construct(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder::<T>::build::<W>(),
            2,
            &raw const (*this).arg_info_storage as *const CTypeInfo,
            Int64Representation::int64_representation(REPRESENTATION),
        );
        (*this).arg_info_storage = [CTypeInfoBuilder::<Local<U>>::build::<X>(), CTypeInfoBuilder::<V>::build::<Y>()];
    }
}

impl<const REPRESENTATION: u8, T: Copy, U: Copy, ArgBuilders2: Copy>
    CFunctionInfoImplObject<REPRESENTATION, CTypeInfoBuilder<T>, CTypeInfoBuilder<U>, ArgBuilders2>
{
    #[inline]
    pub unsafe fn construct<V: Copy, W: Copy, X: Copy>(this: *mut Self)
    where
        V: Type,
        W: Type,
        ArgBuilders2: Build_3<X>,
    {
        CFunctionInfo::construct(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder::<T>::build::<V>(),
            4,
            &raw const (*this).arg_info_storage as *const CTypeInfo,
            Int64Representation::int64_representation(REPRESENTATION),
        );
        (*this).arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<U>::build::<W>(),
            <ArgBuilders2 as Build_3<X>>::build(),
            CTypeInfoBuilder::<*mut FastApiCallbackOptions>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

impl<const REPRESENTATION: u8, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    CFunctionInfoImplCTypeInfoBuilderFastApiCallbackOptions<
        REPRESENTATION,
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<U>,
        CTypeInfoBuilder<V>,
        CTypeInfoBuilder<W>,
        CTypeInfoBuilder<X>,
        CTypeInfoBuilder<Y>,
    >
{
    #[inline]
    pub unsafe fn construct<Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, T2_4: Copy, T2_5: Copy>(this: *mut Self)
    where
        Z: Type,
        T2: Type,
        T2_2: Type,
        T2_3: Type,
        T2_4: Type,
        T2_5: Type,
    {
        CFunctionInfo::construct(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder::<T>::build::<Z>(),
            8,
            &raw const (*this).arg_info_storage as *const CTypeInfo,
            Int64Representation::int64_representation(REPRESENTATION),
        );
        (*this).arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<U>::build::<T2>(),
            CTypeInfoBuilder::<V>::build::<T2_2>(),
            CTypeInfoBuilder::<W>::build::<T2_3>(),
            CTypeInfoBuilder::<X>::build::<T2_4>(),
            CTypeInfoBuilder::<Y>::build::<T2_5>(),
            CTypeInfoBuilder::<*mut FastApiCallbackOptions>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

impl<const REPRESENTATION: u8, T: Copy, U: Copy, ArgBuilders3: Copy, V: Copy, ArgBuilders5: Copy, W: Copy>
    CFunctionInfoImplCTypeInfoBuilder<
        REPRESENTATION,
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<U>,
        ArgBuilders3,
        CTypeInfoBuilder<V>,
        ArgBuilders5,
        CTypeInfoBuilder<W>,
    >
{
    #[inline]
    pub unsafe fn construct<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(this: *mut Self)
    where
        X: Type,
        Y: Type,
        ArgBuilders3: Build_3<Z>,
        T2: Type,
        ArgBuilders5: Build_3<T2_2>,
        T2_3: Type,
    {
        CFunctionInfo::construct(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder::<T>::build::<X>(),
            7,
            &raw const (*this).arg_info_storage as *const CTypeInfo,
            Int64Representation::int64_representation(REPRESENTATION),
        );
        (*this).arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<U>::build::<Y>(),
            <ArgBuilders3 as Build_3<Z>>::build(),
            CTypeInfoBuilder::<V>::build::<T2>(),
            <ArgBuilders5 as Build_3<T2_2>>::build(),
            CTypeInfoBuilder::<W>::build::<T2_3>(),
        ];
    }
}

impl<const REPRESENTATION: u8> CFunctionInfoImplFastApiCallbackOptionsRefCTypeInfoBuilder<REPRESENTATION> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CFunctionInfo::construct(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder::<f64>::build::<TypeInfoHelperF64>(),
            6,
            &raw const (*this).arg_info_storage as *const CTypeInfo,
            Int64Representation::int64_representation(REPRESENTATION),
        );
        (*this).arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<isize>::build::<TypeInfoHelperIsize>(),
            CTypeInfoBuilder::<usize>::build::<TypeInfoHelperUsize>(),
            CTypeInfoBuilder::<*mut FastApiCallbackOptions>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

impl<const REPRESENTATION: u8> CFunctionInfoImplU32CTypeInfoBuilderU32<REPRESENTATION> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CFunctionInfo::construct(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            10,
            &raw const (*this).arg_info_storage as *const CTypeInfo,
            Int64Representation::int64_representation(REPRESENTATION),
        );
        (*this).arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<*mut FastApiCallbackOptions>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

impl<const REPRESENTATION: u8> CFunctionInfoImplObject_2<REPRESENTATION> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CFunctionInfo::construct(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            1,
            &raw const (*this).arg_info_storage as *const CTypeInfo,
            Int64Representation::int64_representation(REPRESENTATION),
        );
        (*this).arg_info_storage = [CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>()];
    }
}

impl<T: Copy> CFunctionInfoImplCTypeInfoBuilder_2<CTypeInfoBuilderNone<T, { CTypeInfoFlags::ClampBit as u8 }>> {
    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self)
    where
        U: Type,
    {
        CFunctionInfo::construct(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder::<f64>::build::<TypeInfoHelperF64>(),
            5,
            &raw const (*this).arg_info_storage as *const CTypeInfo,
            Int64Representation::Number,
        );
        (*this).arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<bool>::build::<TypeInfoHelperBool>(),
            CTypeInfoBuilder::<f64>::build::<TypeInfoHelperF64>(),
            CTypeInfoBuilderNone::<T, { CTypeInfoFlags::ClampBit as u8 }>::build::<U>(),
            CTypeInfoBuilder::<*mut FastApiCallbackOptions>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperBool {
    pub _empty: u8,
}

pub trait Type: Sized {
    unsafe fn type_() -> CTypeInfoType;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperF64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperF32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperI32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperIsize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperU32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperUsize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperVoidPtr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperVoid {
    pub _empty: u8,
}

impl Type for TypeInfoHelperBool {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperBool::type_() }
}

impl Type for TypeInfoHelperF64 {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperF64::type_() }
}

impl Type for TypeInfoHelperF32 {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperF32::type_() }
}

impl Type for TypeInfoHelperI32 {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperI32::type_() }
}

impl Type for TypeInfoHelperIsize {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperIsize::type_() }
}

impl Type for TypeInfoHelperU32 {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperU32::type_() }
}

impl Type for TypeInfoHelperUsize {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperUsize::type_() }
}

impl Type for TypeInfoHelperObject {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperObject::type_() }
}

impl Type for TypeInfoHelperValue {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperValue::type_() }
}

impl Type for TypeInfoHelperVoidPtr {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperVoidPtr::type_() }
}

impl Type for TypeInfoHelperVoid {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperVoid::type_() }
}

impl TypeInfoHelperBool {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::BOOL }
}

impl TypeInfoHelperF64 {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::FLOAT64 }
}

impl TypeInfoHelperF32 {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::FLOAT32 }
}

impl TypeInfoHelperI32 {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::INT32 }
}

impl TypeInfoHelperIsize {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::INT64 }
}

impl TypeInfoHelperU32 {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::UINT32 }
}

impl TypeInfoHelperUsize {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::UINT64 }
}

impl TypeInfoHelperObject {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::V8_VALUE }
}

impl TypeInfoHelperValue {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::V8_VALUE }
}

impl TypeInfoHelperVoidPtr {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::POINTER }
}

impl TypeInfoHelperVoid {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::VOID }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperFastApiCallbackOptions {
    pub _empty: u8,
}

impl TypeInfoHelperFastApiCallbackOptions {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { CTypeInfo::CALLBACK_OPTIONS_TYPE }
}

impl Type for TypeInfoHelperFastApiCallbackOptions {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperFastApiCallbackOptions::type_() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperFastOneByteString {
    pub _empty: u8,
}

impl TypeInfoHelperFastOneByteString {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::SEQ_ONE_BYTE_STRING }
}

impl Type for TypeInfoHelperFastOneByteString {
    #[inline(always)]
    unsafe fn type_() -> CTypeInfoType { TypeInfoHelperFastOneByteString::type_() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilderNone<T, const FLAGS1: u8> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> CTypeInfoBuilder<T> {
    #[inline]
    pub unsafe fn build<U: Copy>() -> CTypeInfo
    where
        U: Type,
    {
        let flags = CTypeInfoFlags::None;
        // Return the same type with the merged flags.
        CTypeInfo::new(<U as Type>::type_(), flags)
    }
}

impl<T: Copy, const FLAGS1: u8> CTypeInfoBuilderNone<T, FLAGS1> {
    #[inline]
    pub unsafe fn build<U: Copy>() -> CTypeInfo
    where
        U: Type,
    {
        let flags = CTypeInfoFlags::flags(FLAGS1);
        // Return the same type with the merged flags.
        CTypeInfo::new(<U as Type>::type_(), flags)
    }
}

pub trait Build_3<T>: Sized {
    unsafe fn build() -> CTypeInfo;
}

impl<T: Copy, U: Copy> Build_3<U> for CTypeInfoBuilder<T>
where
    U: Type,
{
    #[inline(always)]
    unsafe fn build() -> CTypeInfo { CTypeInfoBuilder::<T>::build::<U>() }
}

impl<T: Copy, const FLAGS1: u8, U: Copy> Build_3<U> for CTypeInfoBuilderNone<T, FLAGS1>
where
    U: Type,
{
    #[inline(always)]
    unsafe fn build() -> CTypeInfo { CTypeInfoBuilderNone::<T, FLAGS1>::build::<U>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionLocal<RetBuilder, ArgBuilders0, ArgBuilders1> {
    pub fn_: *const rt::c_void,
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

pub type CFunctionBuilderWithFunctionObjectBoolBool =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<bool>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction<RetBuilder, ArgBuilders0, ArgBuilders1> {
    pub fn_: *const rt::c_void,
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

pub type CFunctionBuilderWithFunctionBoolBool =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<bool>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<bool>>;

pub type CFunctionBuilderWithFunctionFastOneByteStringBool = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionObject<RetBuilder, ArgBuilders1, ArgBuilders2> {
    pub fn_: *const rt::c_void,
    pub _of: std::marker::PhantomData<(RetBuilder, ArgBuilders1, ArgBuilders2)>,
}

pub type CFunctionBuilderWithFunctionBoolI32None = CFunctionBuilderWithFunctionObject<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<i32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
>;

pub type CFunctionBuilderWithFunctionBoolI32FastApiCallbackOptions =
    CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<bool>, CTypeInfoBuilder<f64>, CTypeInfoBuilder<i32>>;

pub type CFunctionBuilderWithFunctionBoolIsizeNone = CFunctionBuilderWithFunctionObject<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<isize, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
>;

pub type CFunctionBuilderWithFunctionBoolIsizeFastApiCallbackOptions =
    CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<bool>, CTypeInfoBuilder<f64>, CTypeInfoBuilder<isize>>;

pub type CFunctionBuilderWithFunctionBoolU32None = CFunctionBuilderWithFunctionObject<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<u32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
>;

pub type CFunctionBuilderWithFunctionBoolU32FastApiCallbackOptions =
    CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<bool>, CTypeInfoBuilder<f64>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionBoolUsizeNone = CFunctionBuilderWithFunctionObject<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<usize, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
>;

pub type CFunctionBuilderWithFunctionBoolUsizeFastApiCallbackOptions =
    CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<bool>, CTypeInfoBuilder<f64>, CTypeInfoBuilder<usize>>;

pub type CFunctionBuilderWithFunctionObjectU32Bool =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<bool>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionObjectValueBool = CFunctionBuilderWithFunctionLocal<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionBuilderWithFunctionBoolVoid = CFunctionBuilderWithFunctionObject<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<*mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionCTypeInfoBuilder_2<ArgBuilders3> {
    pub fn_: *const rt::c_void,
    pub _of: std::marker::PhantomData<ArgBuilders3>,
}

pub type CFunctionBuilderWithFunctionI32 =
    CFunctionBuilderWithFunctionCTypeInfoBuilder_2<CTypeInfoBuilderNone<i32, { CTypeInfoFlags::ClampBit as u8 }>>;

pub type CFunctionBuilderWithFunctionIsize =
    CFunctionBuilderWithFunctionCTypeInfoBuilder_2<CTypeInfoBuilderNone<isize, { CTypeInfoFlags::ClampBit as u8 }>>;

pub type CFunctionBuilderWithFunctionU32 =
    CFunctionBuilderWithFunctionCTypeInfoBuilder_2<CTypeInfoBuilderNone<u32, { CTypeInfoFlags::ClampBit as u8 }>>;

pub type CFunctionBuilderWithFunctionUsize =
    CFunctionBuilderWithFunctionCTypeInfoBuilder_2<CTypeInfoBuilderNone<usize, { CTypeInfoFlags::ClampBit as u8 }>>;

pub type CFunctionBuilderWithFunctionFastOneByteStringF64 = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunctionObjectF64F64 =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<f64>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f64>>;

pub type CFunctionBuilderWithFunctionF64F64 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<f64>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f64>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionCTypeInfoBuilderFastApiCallbackOptions<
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

pub type CFunctionBuilderWithFunctionF32CTypeInfoBuilderFastApiCallbackOptions =
    CFunctionBuilderWithFunctionCTypeInfoBuilderFastApiCallbackOptions<
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<isize>,
        CTypeInfoBuilder<usize>,
        CTypeInfoBuilder<f32>,
        CTypeInfoBuilder<f64>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionCTypeInfoBuilder<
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

pub type CFunctionBuilderWithFunctionF32CTypeInfoBuilder = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionBuilderWithFunctionObjectObjectF64 = CFunctionBuilderWithFunctionLocal<
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionBuilderWithFunctionObjectValueF64 = CFunctionBuilderWithFunctionLocal<
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionBuilderWithFunctionFastOneByteStringF32 = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunctionObjectF32F32 =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<f32>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f32>>;

pub type CFunctionBuilderWithFunctionF32F32 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<f32>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f32>>;

pub type CFunctionBuilderWithFunctionFastOneByteStringI32 = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunctionU32CTypeInfoBuilderNone = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilderNone<i32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilderNone<u32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsFastApiCallbackOptions =
    CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilderNone<i32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<*mut FastApiCallbackOptions>,
    >;

pub type CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsU32 =
    CFunctionBuilderWithFunctionCTypeInfoBuilderFastApiCallbackOptions<
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<u32>,
    >;

pub type CFunctionBuilderWithFunctionU32CTypeInfoBuilder = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunctionI32FastApiCallbackOptions =
    CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<i32>, CTypeInfoBuilder<i32>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionObjectI32I32 =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<i32>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<i32>>;

pub type CFunctionBuilderWithFunctionI32I32 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<i32>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<i32>>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsRefI32 = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunctionFastOneByteStringIsize = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunctionIsizeIsize =
    CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<isize>, CTypeInfoBuilder<isize>, CTypeInfoBuilder<isize>>;

pub type CFunctionBuilderWithFunctionFastOneByteStringU32 = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunctionObjectU32U32 =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<u32>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionU32U32 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<u32>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionValueFastOneByteString = CFunctionBuilderWithFunctionLocal<
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunctionValueValue = CFunctionBuilderWithFunctionLocal<
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionBuilderWithFunctionFastOneByteStringUsize = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunctionUsizeUsize =
    CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<usize>, CTypeInfoBuilder<usize>, CTypeInfoBuilder<usize>>;

pub type CFunctionBuilderWithFunctionFastOneByteStringVoidPtrCTypeInfoBuilder = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilder = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunctionObjectVoid = CFunctionBuilderWithFunctionLocal<
    CTypeInfoBuilder<*mut rt::c_void>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut rt::c_void>,
>;

pub type CFunctionBuilderWithFunctionObjectBoolVoid =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<bool>>;

pub type CFunctionBuilderWithFunctionBoolVoid_2 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<bool>>;

pub type CFunctionBuilderWithFunctionVoid = CFunctionBuilderWithFunctionObject<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<*const FastOneByteString>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionBuilderWithFunctionFastOneByteStringVoidCTypeInfoBuilder = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*const FastOneByteString>,
>;

pub type CFunctionBuilderWithFunctionObjectF64Void = CFunctionBuilderWithFunctionLocal<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilderNone<f64, { CTypeInfoFlags::IsRestrictedBit as u8 }>,
>;

pub type CFunctionBuilderWithFunctionObjectF64Void_2 =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f64>>;

pub type CFunctionBuilderWithFunctionF64Void =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f64>>;

pub type CFunctionBuilderWithFunctionObjectF32Void = CFunctionBuilderWithFunctionLocal<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilderNone<f32, { CTypeInfoFlags::IsRestrictedBit as u8 }>,
>;

pub type CFunctionBuilderWithFunctionObjectF32Void_2 =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f32>>;

pub type CFunctionBuilderWithFunctionF32Void =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f32>>;

pub type CFunctionBuilderWithFunctionObjectI32Void =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<i32>>;

pub type CFunctionBuilderWithFunctionI32Void =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<i32>>;

pub type CFunctionBuilderWithFunctionObjectIsize =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<isize>>;

pub type CFunctionBuilderWithFunctionIsizeVoid =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<isize>>;

pub type CFunctionBuilderWithFunctionObjectU32Void =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionU32Void =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionObjectUsize =
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<usize>>;

pub type CFunctionBuilderWithFunctionUsizeVoid =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<usize>>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderObject = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

pub type CFunctionBuilderWithFunctionObjectObjectVoid = CFunctionBuilderWithFunctionLocal<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionBuilderWithFunctionObjectValueVoid = CFunctionBuilderWithFunctionLocal<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionBuilderWithFunctionValueObject =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<Local<Value>>>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderValue = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<*mut FastApiCallbackOptions>,
>;

impl<T: Copy, U: Copy, ArgBuilders1: Copy>
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, ArgBuilders1>
{
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<T: Copy, U: Copy, V: Copy>
    CFunctionBuilderWithFunction<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, CTypeInfoBuilder<V>>
{
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<T: Copy, U: Copy, ArgBuilders2: Copy>
    CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<T>, CTypeInfoBuilder<U>, ArgBuilders2>
{
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<ArgBuilders3: Copy> CFunctionBuilderWithFunctionCTypeInfoBuilder_2<ArgBuilders3> {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    CFunctionBuilderWithFunctionCTypeInfoBuilderFastApiCallbackOptions<
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<U>,
        CTypeInfoBuilder<V>,
        CTypeInfoBuilder<W>,
        CTypeInfoBuilder<X>,
        CTypeInfoBuilder<Y>,
    >
{
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<T: Copy, U: Copy, ArgBuilders3: Copy, V: Copy, ArgBuilders5: Copy, W: Copy>
    CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<U>,
        ArgBuilders3,
        CTypeInfoBuilder<V>,
        ArgBuilders5,
        CTypeInfoBuilder<W>,
    >
{
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_, _of: std::marker::PhantomData } }
}

impl<T: Copy> CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<bool>, CTypeInfoBuilder<f64>, CTypeInfoBuilder<T>> {
    #[inline]
    pub unsafe fn arg(
        this: *mut Self,
    ) -> CFunctionBuilderWithFunctionObject<
        CTypeInfoBuilder<bool>,
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilderNone<T, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
    > {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::arg_impl(this, rt::zeroed!(IntegerSequence0_2<usize>))
    }

    /// Return a copy of the CFunctionBuilder, but merges the Flags on
    /// ArgBuilder index N with the new Flags passed in the template parameter
    /// pack.
    #[inline]
    pub unsafe fn arg_impl(
        this: *mut Self,
        p1: IntegerSequence0_2<usize>,
    ) -> CFunctionBuilderWithFunctionObject<
        CTypeInfoBuilder<bool>,
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilderNone<T, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
    > {
        CFunctionBuilderWithFunctionObject::<
            CTypeInfoBuilder<bool>,
            CTypeInfoBuilder<f64>,
            CTypeInfoBuilderNone<T, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
        >::new((*this).fn_)
    }
}

impl<T: Copy> CFunctionBuilderWithFunctionCTypeInfoBuilder_2<CTypeInfoBuilder<T>> {
    #[inline]
    pub unsafe fn arg(
        this: *mut Self,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilder_2<CTypeInfoBuilderNone<T, { CTypeInfoFlags::ClampBit as u8 }>>
    {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::arg_impl(this, rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline]
    pub unsafe fn arg_impl(
        this: *mut Self,
        p1: integer_sequence_3<usize>,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilder_2<CTypeInfoBuilderNone<T, { CTypeInfoFlags::ClampBit as u8 }>>
    {
        CFunctionBuilderWithFunctionCTypeInfoBuilder_2::<CTypeInfoBuilderNone<T, { CTypeInfoFlags::ClampBit as u8 }>>::new((*this).fn_)
    }
}

impl<ArgBuilders3: Copy>
    CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        ArgBuilders3,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<*mut FastApiCallbackOptions>,
    >
{
    #[inline]
    pub unsafe fn arg<T: Copy>(
        this: *mut Self,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilderNone<i32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
        CTypeInfoBuilder<u32>,
        T,
        CTypeInfoBuilder<*mut FastApiCallbackOptions>,
    > {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::arg_impl::<T>(this, rt::zeroed!(IntegerSequence0_2_2<usize>))
    }

    #[inline]
    pub unsafe fn arg_impl<T: Copy>(
        this: *mut Self,
        p1: IntegerSequence0_2_2<usize>,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilderNone<i32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
        CTypeInfoBuilder<u32>,
        T,
        CTypeInfoBuilder<*mut FastApiCallbackOptions>,
    > {
        CFunctionBuilderWithFunctionCTypeInfoBuilder::<
            CTypeInfoBuilder<i32>,
            CTypeInfoBuilder<i32>,
            CTypeInfoBuilderNone<i32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
            CTypeInfoBuilder<u32>,
            T,
            CTypeInfoBuilder<*mut FastApiCallbackOptions>,
        >::new((*this).fn_)
    }
}

impl<T: Copy>
    CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<T>>
{
    #[inline]
    pub unsafe fn arg(
        this: *mut Self,
    ) -> CFunctionBuilderWithFunctionLocal<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilderNone<T, { CTypeInfoFlags::IsRestrictedBit as u8 }>,
    > {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::arg_impl(this, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline]
    pub unsafe fn arg_impl(
        this: *mut Self,
        p1: integer_sequence_2<usize>,
    ) -> CFunctionBuilderWithFunctionLocal<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilderNone<T, { CTypeInfoFlags::IsRestrictedBit as u8 }>,
    > {
        CFunctionBuilderWithFunctionLocal::<
            CTypeInfoBuilder<()>,
            CTypeInfoBuilder<Local<Object>>,
            CTypeInfoBuilderNone<T, { CTypeInfoFlags::IsRestrictedBit as u8 }>,
        >::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunctionObjectI32Void {
    #[inline]
    pub unsafe fn build_i32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BIGINT_GUARD.begin() {
            CFunctionInfoImplObjectI32BigInt_2::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperI32>(
                BUILD_INSTANCE_BIGINT.p(),
            );
            BUILD_INSTANCE_BIGINT_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BIGINT.p() as *const CFunctionInfo));
            *v
        }
    }

    #[inline]
    pub unsafe fn build_i32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_NUMBER_GUARD.begin() {
            CFunctionInfoImplObjectI32Number_2::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperI32>(
                BUILD_INSTANCE_NUMBER.p(),
            );
            BUILD_INSTANCE_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

pub static BUILD_INSTANCE_BIGINT: rt::Global<CFunctionInfoImplObjectI32BigInt_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_NUMBER: rt::Global<CFunctionInfoImplObjectI32Number_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub trait New: Sized {
    unsafe fn new(fn_: *const rt::c_void) -> Self;
}

impl<T: Copy, U: Copy, ArgBuilders1: Copy> New
    for CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, ArgBuilders1>
{
    #[inline(always)]
    unsafe fn new(fn_: *const rt::c_void) -> Self {
        CFunctionBuilderWithFunctionLocal::<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, ArgBuilders1>::new(fn_)
    }
}

impl<T: Copy, U: Copy, V: Copy> New
    for CFunctionBuilderWithFunction<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, CTypeInfoBuilder<V>>
{
    #[inline(always)]
    unsafe fn new(fn_: *const rt::c_void) -> Self {
        CFunctionBuilderWithFunction::<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, CTypeInfoBuilder<V>>::new(fn_)
    }
}

impl<T: Copy, U: Copy, ArgBuilders2: Copy> New
    for CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<T>, CTypeInfoBuilder<U>, ArgBuilders2>
{
    #[inline(always)]
    unsafe fn new(fn_: *const rt::c_void) -> Self {
        CFunctionBuilderWithFunctionObject::<CTypeInfoBuilder<T>, CTypeInfoBuilder<U>, ArgBuilders2>::new(fn_)
    }
}

#[cfg(feature = "shell")]
impl New for v8_fast_api_calls::CFunctionBuilderWithFunctionObject {
    #[inline(always)]
    unsafe fn new(fn_: *const rt::c_void) -> Self { v8_fast_api_calls::CFunctionBuilderWithFunctionObject::new(fn_) }
}

pub trait Build: Sized {
    unsafe fn build(this: *mut Self) -> CFunction;
}

pub trait Build_2: Sized {
    unsafe fn build(this: *mut Self) -> CFunction;
}

pub trait Build_4: Sized {
    unsafe fn build(this: *mut Self) -> CFunction;
}

pub trait Build_5: Sized {
    unsafe fn build(this: *mut Self) -> CFunction;
}

pub trait Build_6: Sized {
    unsafe fn build(this: *mut Self) -> CFunction;
}

pub trait Build_7: Sized {
    unsafe fn build(this: *mut Self) -> CFunction;
}

pub trait Build_8: Sized {
    unsafe fn build(this: *mut Self) -> CFunction;
}

pub trait Build_9: Sized {
    unsafe fn build(this: *mut Self) -> CFunction;
}

pub trait Build_10: Sized {
    unsafe fn build(this: *mut Self) -> CFunction;
}

pub trait Build_11: Sized {
    unsafe fn build(this: *mut Self) -> CFunction;
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionObjectBoolBool {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectBoolBool::build_bool_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionObjectBoolBool {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectBoolBool::build_bool_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionBoolBool {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionBoolBool::build_bool_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionBoolBool {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionBoolBool::build_bool_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionFastOneByteStringBool {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringBool::build_fast_one_byte_string_bool_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionFastOneByteStringBool {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringBool::build_fast_one_byte_string_bool_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build for CFunctionBuilderWithFunctionObjectU32Bool {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectU32Bool::build_u32_bool_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_2 for CFunctionBuilderWithFunctionObjectU32Bool {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectU32Bool::build_u32_bool_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build for CFunctionBuilderWithFunctionObjectValueBool {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectValueBool::build_value_bool_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_2 for CFunctionBuilderWithFunctionObjectValueBool {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectValueBool::build_value_bool_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build for CFunctionBuilderWithFunctionBoolVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionBoolVoid::build_void_bigint(this) }
}

#[cfg(feature = "shell")]
impl Build_2 for CFunctionBuilderWithFunctionBoolVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionBoolVoid::build_void_number(this) }
}

#[cfg(feature = "cctest")]
impl Build_4 for CFunctionBuilderWithFunctionFastOneByteStringF64 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringF64::build_fast_one_byte_string_f64_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_5 for CFunctionBuilderWithFunctionFastOneByteStringF64 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringF64::build_fast_one_byte_string_f64_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_6 for CFunctionBuilderWithFunctionObjectF64F64 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectF64F64::build_f64_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_7 for CFunctionBuilderWithFunctionObjectF64F64 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectF64F64::build_f64_number(this) }
}

#[cfg(feature = "cctest")]
impl Build_4 for CFunctionBuilderWithFunctionF64F64 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionF64F64::build_f64_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_5 for CFunctionBuilderWithFunctionF64F64 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionF64F64::build_f64_number(this) }
}

#[cfg(feature = "shell")]
impl Build_8 for CFunctionBuilderWithFunctionF32CTypeInfoBuilderFastApiCallbackOptions {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionF32CTypeInfoBuilderFastApiCallbackOptions::build_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_9 for CFunctionBuilderWithFunctionF32CTypeInfoBuilderFastApiCallbackOptions {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionF32CTypeInfoBuilderFastApiCallbackOptions::build_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build_10 for CFunctionBuilderWithFunctionF32CTypeInfoBuilder {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionF32CTypeInfoBuilder::build_usize_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_11 for CFunctionBuilderWithFunctionF32CTypeInfoBuilder {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionF32CTypeInfoBuilder::build_usize_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build_6 for CFunctionBuilderWithFunctionObjectObjectF64 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectObjectF64::build_object_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_7 for CFunctionBuilderWithFunctionObjectObjectF64 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectObjectF64::build_object_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build_6 for CFunctionBuilderWithFunctionObjectValueF64 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectValueF64::build_value_f64_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_7 for CFunctionBuilderWithFunctionObjectValueF64 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectValueF64::build_value_f64_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_4 for CFunctionBuilderWithFunctionFastOneByteStringF32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringF32::build_fast_one_byte_string_f32_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_5 for CFunctionBuilderWithFunctionFastOneByteStringF32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringF32::build_fast_one_byte_string_f32_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_6 for CFunctionBuilderWithFunctionObjectF32F32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectF32F32::build_f32_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_7 for CFunctionBuilderWithFunctionObjectF32F32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectF32F32::build_f32_number(this) }
}

#[cfg(feature = "cctest")]
impl Build_4 for CFunctionBuilderWithFunctionF32F32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionF32F32::build_f32_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_5 for CFunctionBuilderWithFunctionF32F32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionF32F32::build_f32_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionFastOneByteStringI32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringI32::build_fast_one_byte_string_i32_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionFastOneByteStringI32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringI32::build_fast_one_byte_string_i32_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build_8 for CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsU32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsU32::build_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_9 for CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsU32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsU32::build_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build_10 for CFunctionBuilderWithFunctionU32CTypeInfoBuilder {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionU32CTypeInfoBuilder::build_u32_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_11 for CFunctionBuilderWithFunctionU32CTypeInfoBuilder {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionU32CTypeInfoBuilder::build_u32_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build for CFunctionBuilderWithFunctionI32FastApiCallbackOptions {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionI32FastApiCallbackOptions::build_i32_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_2 for CFunctionBuilderWithFunctionI32FastApiCallbackOptions {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionI32FastApiCallbackOptions::build_i32_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionObjectI32I32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectI32I32::build_i32_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionObjectI32I32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectI32I32::build_i32_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionI32I32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionI32I32::build_i32_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionI32I32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionI32I32::build_i32_number(this) }
}

#[cfg(feature = "shell")]
impl Build for CFunctionBuilderWithFunctionFastApiCallbackOptionsRefI32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsRefI32::build_fast_api_callback_options_i32_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_2 for CFunctionBuilderWithFunctionFastApiCallbackOptionsRefI32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsRefI32::build_fast_api_callback_options_i32_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build for v8_fast_api_calls::CFunctionBuilderWithFunctionObject {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        v8_fast_api_calls::CFunctionBuilderWithFunctionObject::build_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_2 for v8_fast_api_calls::CFunctionBuilderWithFunctionObject {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        v8_fast_api_calls::CFunctionBuilderWithFunctionObject::build_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionFastOneByteStringIsize {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringIsize::build_fast_one_byte_string_isize_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionFastOneByteStringIsize {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringIsize::build_fast_one_byte_string_isize_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionFastOneByteStringU32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringU32::build_fast_one_byte_string_u32_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionFastOneByteStringU32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringU32::build_fast_one_byte_string_u32_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionObjectU32U32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectU32U32::build_u32_u32_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionObjectU32U32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectU32U32::build_u32_u32_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionU32U32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionU32U32::build_u32_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionU32U32 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionU32U32::build_u32_number(this) }
}

#[cfg(feature = "benchmarks")]
impl Build for CFunctionBuilderWithFunctionValueFastOneByteString {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionValueFastOneByteString::build_fast_one_byte_string_bigint(this)
    }
}

#[cfg(feature = "benchmarks")]
impl Build_2 for CFunctionBuilderWithFunctionValueFastOneByteString {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionValueFastOneByteString::build_fast_one_byte_string_number(this)
    }
}

#[cfg(feature = "benchmarks")]
impl Build for CFunctionBuilderWithFunctionValueValue {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionValueValue::build_value_u32_bigint(this)
    }
}

#[cfg(feature = "benchmarks")]
impl Build_2 for CFunctionBuilderWithFunctionValueValue {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionValueValue::build_value_u32_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionFastOneByteStringUsize {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringUsize::build_fast_one_byte_string_usize_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionFastOneByteStringUsize {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringUsize::build_fast_one_byte_string_usize_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionFastOneByteStringVoidPtrCTypeInfoBuilder {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringVoidPtrCTypeInfoBuilder::build_fast_one_byte_string_void_ptr_c_type_info_builder_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionFastOneByteStringVoidPtrCTypeInfoBuilder {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringVoidPtrCTypeInfoBuilder::build_fast_one_byte_string_void_ptr_c_type_info_builder_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build for CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilder {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilder::build_fast_api_callback_options_void_ptr_c_type_info_builder_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_2 for CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilder {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilder::build_fast_api_callback_options_void_ptr_c_type_info_builder_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build for CFunctionBuilderWithFunctionObjectVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectVoid::build_void_bigint(this) }
}

#[cfg(feature = "shell")]
impl Build_2 for CFunctionBuilderWithFunctionObjectVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectVoid::build_void_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionObjectBoolVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectBoolVoid::build_bool_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionObjectBoolVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectBoolVoid::build_bool_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionBoolVoid_2 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionBoolVoid_2::build_bool_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionBoolVoid_2 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionBoolVoid_2::build_bool_number(this) }
}

#[cfg(feature = "shell")]
impl Build for CFunctionBuilderWithFunctionVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionVoid::build_fast_one_byte_string_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_2 for CFunctionBuilderWithFunctionVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionVoid::build_fast_one_byte_string_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionFastOneByteStringVoidCTypeInfoBuilder {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringVoidCTypeInfoBuilder::build_fast_one_byte_string_void_c_type_info_builder_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionFastOneByteStringVoidCTypeInfoBuilder {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastOneByteStringVoidCTypeInfoBuilder::build_fast_one_byte_string_void_c_type_info_builder_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_6 for CFunctionBuilderWithFunctionObjectF64Void_2 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectF64Void_2::build_f64_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_7 for CFunctionBuilderWithFunctionObjectF64Void_2 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectF64Void_2::build_f64_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_4 for CFunctionBuilderWithFunctionF64Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionF64Void::build_f64_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_5 for CFunctionBuilderWithFunctionF64Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionF64Void::build_f64_number(this) }
}

#[cfg(feature = "cctest")]
impl Build_6 for CFunctionBuilderWithFunctionObjectF32Void_2 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectF32Void_2::build_f32_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_7 for CFunctionBuilderWithFunctionObjectF32Void_2 {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectF32Void_2::build_f32_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_4 for CFunctionBuilderWithFunctionF32Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionF32Void::build_f32_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_5 for CFunctionBuilderWithFunctionF32Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionF32Void::build_f32_number(this) }
}

impl Build for CFunctionBuilderWithFunctionObjectI32Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectI32Void::build_i32_bigint(this) }
}

impl Build_2 for CFunctionBuilderWithFunctionObjectI32Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectI32Void::build_i32_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionI32Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionI32Void::build_i32_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionI32Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionI32Void::build_i32_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionObjectIsize {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectIsize::build_isize_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionObjectIsize {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectIsize::build_isize_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionIsizeVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionIsizeVoid::build_isize_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionIsizeVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionIsizeVoid::build_isize_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionObjectU32Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectU32Void::build_u32_void_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionObjectU32Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectU32Void::build_u32_void_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionU32Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionU32Void::build_u32_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionU32Void {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionU32Void::build_u32_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionObjectUsize {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectUsize::build_usize_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionObjectUsize {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionObjectUsize::build_usize_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionUsizeVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionUsizeVoid::build_usize_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionUsizeVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionUsizeVoid::build_usize_number(this) }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderObject {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderObject::build_fast_api_callback_options_void_c_type_info_builder_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderObject {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderObject::build_fast_api_callback_options_void_c_type_info_builder_number(this)
    }
}

#[cfg(feature = "shell")]
impl Build for CFunctionBuilderWithFunctionObjectObjectVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectObjectVoid::build_object_bigint(this)
    }
}

#[cfg(feature = "shell")]
impl Build_2 for CFunctionBuilderWithFunctionObjectObjectVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectObjectVoid::build_object_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionObjectValueVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectValueVoid::build_value_void_bigint(this)
    }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionObjectValueVoid {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionObjectValueVoid::build_value_void_number(this)
    }
}

#[cfg(feature = "cctest")]
impl Build for CFunctionBuilderWithFunctionValueObject {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionValueObject::build_value_bigint(this) }
}

#[cfg(feature = "cctest")]
impl Build_2 for CFunctionBuilderWithFunctionValueObject {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction { CFunctionBuilderWithFunctionValueObject::build_value_number(this) }
}

#[cfg(feature = "benchmarks")]
impl Build for CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderValue {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderValue::build_fast_api_callback_options_void_c_type_info_builder_bigint(this)
    }
}

#[cfg(feature = "benchmarks")]
impl Build_2 for CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderValue {
    #[inline(always)]
    unsafe fn build(this: *mut Self) -> CFunction {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidCTypeInfoBuilderValue::build_fast_api_callback_options_void_c_type_info_builder_number(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilder {
    pub _empty: u8,
}

impl CFunctionBuilder {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn fn_<T: Copy, U: Copy>(this: *mut Self, fn_: Option<T>) -> U
    where
        U: New,
    {
        <U as New>::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_f64<Args2: Copy>(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f64, Args2, *mut FastApiCallbackOptions) -> bool>,
    ) -> CFunctionBuilderWithFunctionObject<CTypeInfoBuilder<bool>, CTypeInfoBuilder<f64>, CTypeInfoBuilder<Args2>>
    {
        CFunctionBuilderWithFunctionObject::<CTypeInfoBuilder<bool>, CTypeInfoBuilder<f64>, CTypeInfoBuilder<Args2>>::new(rt::fn_address_with(fn_, rt::Signature::new(4, 0b10, false)) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_bool<Args3: Copy>(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, bool, f64, Args3, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilder_2<CTypeInfoBuilder<Args3>> {
        CFunctionBuilderWithFunctionCTypeInfoBuilder_2::<CTypeInfoBuilder<Args3>>::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(5, 0b100, true),
        ) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_fast_one_byte_string<R: Copy>(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> R>,
    ) -> CFunctionBuilderWithFunction<
        CTypeInfoBuilder<R>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<*const FastOneByteString>,
    > {
        CFunctionBuilderWithFunction::<
            CTypeInfoBuilder<R>,
            CTypeInfoBuilder<Local<Object>>,
            CTypeInfoBuilder<*const FastOneByteString>,
        >::new(rt::fn_address_with(fn_, rt::Signature::new(2, 0, true)) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_fast_api_callback_options<T: Copy, R: Copy, Args1: Copy, const N: bool>(
        this: *mut Self,
        fn_: Option<T>,
    ) -> CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<R>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<Args1>>
    {
        CFunctionBuilderWithFunctionLocal::<CTypeInfoBuilder<R>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<Args1>>::new(rt::fn_address_with(fn_, rt::Signature::new(3, 0b10, N)) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_fn<T: Copy, R: Copy, Args1: Copy, const N: bool>(
        this: *mut Self,
        fn_: Option<T>,
    ) -> CFunctionBuilderWithFunction<CTypeInfoBuilder<R>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<Args1>>
    {
        CFunctionBuilderWithFunction::<CTypeInfoBuilder<R>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<Args1>>::new(rt::fn_address_with(fn_, rt::Signature::new(2, 0b10, N)) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_local<T: Copy>(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunctionLocal<
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<T>>,
    > {
        CFunctionBuilderWithFunctionLocal::<
            CTypeInfoBuilder<f64>,
            CTypeInfoBuilder<Local<Object>>,
            CTypeInfoBuilder<Local<T>>,
        >::new(rt::fn_address_with(fn_, rt::Signature::new(3, 0, true)) as *const rt::c_void)
    }
}

pub trait Fn_2<T, R, Args1, const N: bool>: Sized {
    unsafe fn fn_(
        this: *mut CFunctionBuilder,
        fn_: Option<T>,
    ) -> CFunctionBuilderWithFunction<CTypeInfoBuilder<R>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<Args1>>;
}

pub trait Fn<T, R, Args1, const N: bool>: Sized {
    unsafe fn fn_(
        this: *mut CFunctionBuilder,
        fn_: Option<T>,
    ) -> CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<R>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<Args1>>;
}

pub trait Fn_3<Args2, Args3, Args4, Args5, Args6, R>: Sized {
    unsafe fn fn_(
        this: *mut CFunctionBuilder,
        fn_: Option<unsafe fn(usize, i32, Args2, Args3, Args4, Args5, Args6, *mut FastApiCallbackOptions) -> R>,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilderFastApiCallbackOptions<
        CTypeInfoBuilder<R>,
        CTypeInfoBuilder<Args2>,
        CTypeInfoBuilder<Args3>,
        CTypeInfoBuilder<Args4>,
        CTypeInfoBuilder<Args5>,
        CTypeInfoBuilder<Args6>,
    >;
}

pub trait Fn_4<Args2, Args3, Args4, Args5, Args6, R>: Sized {
    unsafe fn fn_(
        this: *mut CFunctionBuilder,
        fn_: Option<unsafe fn(usize, i32, Args2, Args3, Args4, Args5, Args6) -> R>,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<R>,
        CTypeInfoBuilder<Args2>,
        CTypeInfoBuilder<Args3>,
        CTypeInfoBuilder<Args4>,
        CTypeInfoBuilder<Args5>,
        CTypeInfoBuilder<Args6>,
    >;
}

impl<R: Copy> Fn_2<unsafe fn(usize, *const FastOneByteString) -> R, R, *const FastOneByteString, false>
    for CFunctionBuilder
{
    #[inline(always)]
    unsafe fn fn_(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> R>,
    ) -> CFunctionBuilderWithFunction<
        CTypeInfoBuilder<R>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<*const FastOneByteString>,
    > {
        CFunctionBuilder::fn_fast_one_byte_string::<R>(this, fn_)
    }
}

impl<T: Copy, U: Copy, const N: bool> Fn<T, U, f64, N> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        this: *mut Self,
        fn_: Option<T>,
    ) -> CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f64>>
    {
        CFunctionBuilder::fn_fast_api_callback_options::<T, U, f64, N>(this, fn_)
    }
}

impl<T: Copy, U: Copy, const N: bool> Fn<T, U, f32, N> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        this: *mut Self,
        fn_: Option<T>,
    ) -> CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f32>>
    {
        CFunctionBuilder::fn_fast_api_callback_options::<T, U, f32, N>(this, fn_)
    }
}

impl<T: Copy, U: Copy, const N: bool> Fn_2<T, U, f64, N> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        this: *mut Self,
        fn_: Option<T>,
    ) -> CFunctionBuilderWithFunction<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f64>> {
        CFunctionBuilder::fn_fn::<T, U, f64, N>(this, fn_)
    }
}

impl<T: Copy, U: Copy, const N: bool> Fn_2<T, U, f32, N> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        this: *mut Self,
        fn_: Option<T>,
    ) -> CFunctionBuilderWithFunction<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f32>> {
        CFunctionBuilder::fn_fn::<T, U, f32, N>(this, fn_)
    }
}

#[cfg(feature = "shell")]
impl Fn_3<u32, isize, usize, f32, f64, f64> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunctionF32CTypeInfoBuilderFastApiCallbackOptions {
        CFunctionBuilder::fn_i32_f64_fast_api_callback_options(this, fn_)
    }
}

#[cfg(feature = "shell")]
impl Fn_4<u32, isize, usize, f32, f64, f64> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>,
    ) -> CFunctionBuilderWithFunctionF32CTypeInfoBuilder {
        CFunctionBuilder::fn_i32_f64_fn(this, fn_)
    }
}

impl<T: Copy> Fn<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64, f64, Local<T>, false>
    for CFunctionBuilder
{
    #[inline(always)]
    unsafe fn fn_(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunctionLocal<
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<T>>,
    > {
        CFunctionBuilder::fn_local::<T>(this, fn_)
    }
}

#[cfg(feature = "shell")]
impl Fn_3<i32, i32, u32, u32, u32, i32> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsU32 {
        CFunctionBuilder::fn_i32_u32_fast_api_callback_options(this, fn_)
    }
}

#[cfg(feature = "shell")]
impl Fn_4<i32, i32, u32, u32, *mut FastApiCallbackOptions, i32> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunctionU32CTypeInfoBuilder {
        CFunctionBuilder::fn_i32_fast_api_callback_options(this, fn_)
    }
}

impl<T: Copy> CFunctionArgUnwrap<Option<T>> {
    pub unsafe fn make<U: Copy>(func: Option<T>, int64_rep: Int64Representation) -> CFunction
    where
        U: Build_2 + New + Build,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <U as Build_2>::build(&mut CFunctionBuilder::fn_::<T, U>(&mut CFunctionBuilder::new(), func));
        }
        <U as Build>::build(&mut CFunctionBuilder::fn_::<T, U>(&mut CFunctionBuilder::new(), func))
    }

    pub unsafe fn make_int64_representation<U: Copy, V: Copy, const N: bool>(
        func: Option<T>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilderWithFunction<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<V>>:
            Build_5 + Build_4,
        CFunctionBuilder: Fn_2<T, U, V, N>,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunction<
                CTypeInfoBuilder<U>,
                CTypeInfoBuilder<Local<Object>>,
                CTypeInfoBuilder<V>,
            > as Build_5>::build(&mut <CFunctionBuilder as Fn_2<T, U, V, N>>::fn_(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        <CFunctionBuilderWithFunction<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<V>> as Build_4>::build(&mut <CFunctionBuilder as Fn_2<T, U, V, N>>::fn_(&mut CFunctionBuilder::new(), func))
    }

    pub unsafe fn make_int64_representation_2<U: Copy, V: Copy, const N: bool>(
        func: Option<T>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<V>>:
            Build_7 + Build_6,
        CFunctionBuilder: Fn<T, U, V, N>,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunctionLocal<
                CTypeInfoBuilder<U>,
                CTypeInfoBuilder<Local<Object>>,
                CTypeInfoBuilder<V>,
            > as Build_7>::build(&mut <CFunctionBuilder as Fn<T, U, V, N>>::fn_(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        <CFunctionBuilderWithFunctionLocal<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<V>> as Build_6>::build(&mut <CFunctionBuilder as Fn<T, U, V, N>>::fn_(&mut CFunctionBuilder::new(), func))
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, T, U, V, W, X) -> Y>>
{
    pub unsafe fn make_int64_representation_3(
        func: Option<unsafe fn(usize, i32, T, U, V, W, X) -> Y>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilderWithFunctionCTypeInfoBuilder<
            CTypeInfoBuilder<Y>,
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<W>,
            CTypeInfoBuilder<X>,
        >: Build_11 + Build_10,
        CFunctionBuilder: Fn_4<T, U, V, W, X, Y>,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunctionCTypeInfoBuilder<
                CTypeInfoBuilder<Y>,
                CTypeInfoBuilder<T>,
                CTypeInfoBuilder<U>,
                CTypeInfoBuilder<V>,
                CTypeInfoBuilder<W>,
                CTypeInfoBuilder<X>,
            > as Build_11>::build(&mut <CFunctionBuilder as Fn_4<T, U, V, W, X, Y>>::fn_(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        <CFunctionBuilderWithFunctionCTypeInfoBuilder<
            CTypeInfoBuilder<Y>,
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<W>,
            CTypeInfoBuilder<X>,
        > as Build_10>::build(&mut <CFunctionBuilder as Fn_4<T, U, V, W, X, Y>>::fn_(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, T, U, V, W, X, *mut FastApiCallbackOptions) -> Y>>
{
    pub unsafe fn make_int64_representation_4(
        func: Option<unsafe fn(usize, i32, T, U, V, W, X, *mut FastApiCallbackOptions) -> Y>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilderWithFunctionCTypeInfoBuilderFastApiCallbackOptions<
            CTypeInfoBuilder<Y>,
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<W>,
            CTypeInfoBuilder<X>,
        >: Build_9 + Build_8,
        CFunctionBuilder: Fn_3<T, U, V, W, X, Y>,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunctionCTypeInfoBuilderFastApiCallbackOptions<
                CTypeInfoBuilder<Y>,
                CTypeInfoBuilder<T>,
                CTypeInfoBuilder<U>,
                CTypeInfoBuilder<V>,
                CTypeInfoBuilder<W>,
                CTypeInfoBuilder<X>,
            > as Build_9>::build(&mut <CFunctionBuilder as Fn_3<T, U, V, W, X, Y>>::fn_(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        <CFunctionBuilderWithFunctionCTypeInfoBuilderFastApiCallbackOptions<
            CTypeInfoBuilder<Y>,
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<W>,
            CTypeInfoBuilder<X>,
        > as Build_8>::build(&mut <CFunctionBuilder as Fn_3<T, U, V, W, X, Y>>::fn_(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

pub const FAST_API_POINTER_TAG: u16 = 40 - 1;
