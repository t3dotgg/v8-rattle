// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use std::marker::PhantomData;
use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_value::Value;
use crate::lib::utility::{integer_sequence_3, integer_sequence_4, integer_sequence_5, integer_sequence_7};
#[cfg(feature = "shell")]
use crate::src::d8::copies::include::v8_fast_api_calls::CFunctionBuilderWithFunctionObject;
use rt::{Place as _, Ptr, Text as _};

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

pub type CTypeInfoFlags = u8;
pub mod c_type_info_flags {
    pub const NONE: u8 = 0;
    /// Must be an ArrayBuffer or TypedArray
    pub const ALLOW_SHARED_BIT: u8 = 1 << 0;
    /// T must be integral
    pub const ENFORCE_RANGE_BIT: u8 = 1 << 1;
    /// T must be integral
    pub const CLAMP_BIT: u8 = 1 << 2;
    /// T must be float or double
    pub const IS_RESTRICTED_BIT: u8 = 1 << 3;
}

impl CTypeInfo {
    /// CALLBACK_OPTIONS_TYPE is not part of the Type enum
    /// because it is only used internally. Use value 255 that is larger
    /// than any valid Type enum.
    pub const CALLBACK_OPTIONS_TYPE: CTypeInfoType = 255;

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
    pub data: Ptr<i8>,
    pub length: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfo {
    pub return_info: CTypeInfo,
    pub repr: Int64Representation,
    pub arg_count: u32,
    pub arg_info: Ptr<CTypeInfo>,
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
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::BigInt as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CFunctionInfo {
    #[inline]
    pub unsafe fn return_info(&self) -> Ptr<CTypeInfo> { self.return_info.p() }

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
            && self.arg_info.offset(self.arg_count.wrapping_sub(1) as isize).get_type()
                == CTypeInfo::CALLBACK_OPTIONS_TYPE
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunction {
    pub address: Ptr<rt::c_void>,
    pub type_info: Ptr<CFunctionInfo>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionArgUnwrap<F> {
    pub _empty: u8,
    pub _of: PhantomData<F>,
}

impl CFunction {
    #[inline]
    pub unsafe fn return_info(self) -> Ptr<CTypeInfo> { self.type_info.return_info() }

    #[inline]
    pub unsafe fn argument_info(self, index: u32) -> Ptr<CTypeInfo> { self.type_info.argument_info(index) }

    #[inline]
    pub unsafe fn argument_count(self) -> u32 { self.type_info.argument_count() }

    #[inline]
    pub unsafe fn get_address(self) -> Ptr<rt::c_void> { self.address }

    #[inline]
    pub unsafe fn get_type_info(self) -> Ptr<CFunctionInfo> { self.type_info }

    #[inline]
    pub unsafe fn make<T: Copy, U: Copy, V: Copy, W: Copy>(func: Option<T>, int64_rep: Int64Representation) -> Self
    where
        CFunctionArgUnwrap<Option<T>>: Make<T, U, V, W>,
    {
        let result = <CFunctionArgUnwrap<Option<T>> as Make<T, U, V, W>>::make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn make_3<T: Copy, U: Copy, V: Copy, const N: bool>(
        func: Option<unsafe fn(usize, T) -> U>,
        int64_rep: Int64Representation,
    ) -> Self
    where
        CFunctionBuilder: Fn__2<T, U, V, N>,
        CFunctionBuilderWithFunction<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<V>>:
            Build_7 + Build_6,
    {
        let result = CFunctionArgUnwrap::<Option<unsafe fn(usize, T) -> U>>::make_int64_representation_2::<V, N>(
            func, int64_rep,
        );
        result
    }

    #[inline]
    pub unsafe fn make_2<T: Copy, U: Copy, V: Copy, const N: bool>(
        func: Option<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U>,
        int64_rep: Int64Representation,
    ) -> Self
    where
        CFunctionBuilder: Fn_<T, U, V, N>,
        CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<Local<Object>>,
            CTypeInfoBuilder<V>,
        >: Build_9 + Build_8,
    {
        let result = CFunctionArgUnwrap::<Option<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U>>::make_int64_representation_3::<V, N>(func, int64_rep);
        result
    }
}

pub trait Make<T, U, V, W>: Sized {
    unsafe fn make(func: Option<T>, int64_rep: Int64Representation) -> CFunction;
}

pub type CFunctionArgUnwrap_2 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool>>;

pub type CFunctionArgUnwrap_3 = CFunctionArgUnwrap<Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>>;

pub type CFunctionArgUnwrap_4 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>>;

pub type CFunctionArgUnwrap_5 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>>;

pub type CFunctionArgUnwrap_6 = CFunctionArgUnwrap<
    Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
>;

pub type CFunctionArgUnwrap_7 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>>;

pub type CFunctionArgUnwrap_8 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>>;

pub type CFunctionArgUnwrap_9 =
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32>>;

/// A struct which may be passed to a fast call callback, like so:
/// \code
///   void FastMethodWithOptions(int param, FastApiCallbackOptions& options);
/// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallbackOptions {
    pub isolate: Ptr<Isolate>,
    /// The `data` passed to the FunctionTemplate constructor, or `undefined`.
    pub data: Local<Data>,
}

impl FastApiCallbackOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { isolate: Ptr::null(), data: Local::new() } }

    /// Creates a new instance of FastApiCallbackOptions for testing purpose.  The
    /// returned instance may be filled with mock data.
    #[inline]
    pub unsafe fn create_for_testing(isolate: Ptr<Isolate>) -> Self { Self::new() }

    /// The `data` passed to the FunctionTemplate constructor as `v8::Data`.
    #[inline(always)]
    pub unsafe fn data_v2(self) -> Local<Data> { self.data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    const REPRESENTATION: u8,
    RetBuilder,
    ArgBuilders0,
    ArgBuilders1,
> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 3],
    pub _of: PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

rt::derives!([const REPRESENTATION: u8, RetBuilder: Copy, ArgBuilders0: Copy, ArgBuilders1: Copy] CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<REPRESENTATION, RetBuilder, ArgBuilders0, ArgBuilders1>, base: CFunctionInfo);

pub type CFunctionInfoImplFastApiCallbackOptionsBoolBigInt = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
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
    pub _of: PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

rt::derives!([const REPRESENTATION: u8, RetBuilder: Copy, ArgBuilders0: Copy, ArgBuilders1: Copy] CFunctionInfoImpl<REPRESENTATION, RetBuilder, ArgBuilders0, ArgBuilders1>, base: CFunctionInfo);

pub type CFunctionInfoImplBoolBigIntBool = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplBoolBigIntFastOneByteString = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsU32Bool = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsValueBool = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplCTypeInfoBuilder<const REPRESENTATION: u8, RetBuilder, ArgBuilders1, ArgBuilders2> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 4],
    pub _of: PhantomData<(RetBuilder, ArgBuilders1, ArgBuilders2)>,
}

rt::derives!([const REPRESENTATION: u8, RetBuilder: Copy, ArgBuilders1: Copy, ArgBuilders2: Copy] CFunctionInfoImplCTypeInfoBuilder<REPRESENTATION, RetBuilder, ArgBuilders1, ArgBuilders2>, base: CFunctionInfo);

pub type CFunctionInfoImplVoidCTypeInfoBuilderBigInt = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Ptr<rt::c_void>>,
>;

pub type CFunctionInfoImplF64BigIntFastOneByteString = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsF64BigInt = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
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
pub struct CFunctionInfoImplCTypeInfoBuilderObject<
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
    pub _of: PhantomData<(RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6)>,
}

rt::derives!([const REPRESENTATION: u8, RetBuilder: Copy, ArgBuilders2: Copy, ArgBuilders3: Copy, ArgBuilders4: Copy, ArgBuilders5: Copy, ArgBuilders6: Copy] CFunctionInfoImplCTypeInfoBuilderObject<REPRESENTATION, RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6>, base: CFunctionInfo);

pub type CFunctionInfoImplU32CTypeInfoBuilderF64BigInt = CFunctionInfoImplCTypeInfoBuilderObject<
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
pub struct CFunctionInfoImplCTypeInfoBuilderI32<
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
    pub _of: PhantomData<(RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6)>,
}

rt::derives!([const REPRESENTATION: u8, RetBuilder: Copy, ArgBuilders2: Copy, ArgBuilders3: Copy, ArgBuilders4: Copy, ArgBuilders5: Copy, ArgBuilders6: Copy] CFunctionInfoImplCTypeInfoBuilderI32<REPRESENTATION, RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6>, base: CFunctionInfo);

pub type CFunctionInfoImplU32CTypeInfoBuilderObjectBigInt = CFunctionInfoImplCTypeInfoBuilderI32<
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
pub struct CFunctionInfoImplU32CTypeInfoBuilderI32<const REPRESENTATION: u8> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 6],
}

rt::derives!([const REPRESENTATION: u8] CFunctionInfoImplU32CTypeInfoBuilderI32<REPRESENTATION>, base: CFunctionInfo);

pub type CFunctionInfoImplFastApiCallbackOptionsObjectBigInt = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsValueF64 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplF32BigIntFastOneByteString = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsF32BigInt = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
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

pub type CFunctionInfoImplI32FastOneByteStringBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplI32CTypeInfoBuilderU32<const REPRESENTATION: u8> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 10],
}

rt::derives!([const REPRESENTATION: u8] CFunctionInfoImplI32CTypeInfoBuilderU32<REPRESENTATION>, base: CFunctionInfo);

pub type CFunctionInfoImplI32CTypeInfoBuilderI32BigInt = CFunctionInfoImplCTypeInfoBuilderObject<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplI32CTypeInfoBuilderObjectBigInt = CFunctionInfoImplCTypeInfoBuilderI32<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsBigInt = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsI32BigInt = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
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

pub type CFunctionInfoImplI32FastApiCallbackOptionsBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplObject<const REPRESENTATION: u8> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 1],
}

rt::derives!([const REPRESENTATION: u8] CFunctionInfoImplObject<REPRESENTATION>, base: CFunctionInfo);

pub type CFunctionInfoImplIsizeBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplIsizeCTypeInfoBuilderBigInt = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplU32BigIntFastOneByteString = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsU32U32 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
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

pub type CFunctionInfoImplFastApiCallbackOptionsFastOneByteStringBigInt =
    CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
        { Int64Representation::BigInt as u8 },
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<Local<Value>>,
        CTypeInfoBuilder<Ptr<FastOneByteString>>,
    >;

pub type CFunctionInfoImplFastApiCallbackOptionsValueU32 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplUsizeBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplUsizeCTypeInfoBuilderBigInt = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplVoidPtrBigIntFastOneByteString = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplVoidPtrBigIntFastApiCallbackOptions = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsVoidBigInt = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<rt::c_void>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsBoolBigInt_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplVoidBoolBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplObjectCTypeInfoBuilderBigInt = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionInfoImplVoidFastOneByteStringBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsF64BigInt_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplVoidF64BigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsF32BigInt_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplVoidF32BigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsI32BigInt_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplVoidI32BigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsIsizeBigInt = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplVoidIsizeBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsU32Void = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplVoidU32BigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsUsizeBigInt = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplVoidUsizeBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplVoidFastApiCallbackOptionsBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsObjectBigInt_2 =
    CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
        { Int64Representation::BigInt as u8 },
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<Object>>,
    >;

pub type CFunctionInfoImplFastApiCallbackOptionsValueVoid = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplVoidValueBigInt = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplVoidFastApiCallbackOptionsBigInt_2 = CFunctionInfoImpl<
    { Int64Representation::BigInt as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsBoolNumber = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplBoolNumberBool = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplBoolNumberFastOneByteString = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplI32CTypeInfoBuilderNone = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<i32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
>;

pub type CFunctionInfoImplIsizeCTypeInfoBuilderNumberBool = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<isize, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
>;

pub type CFunctionInfoImplU32CTypeInfoBuilderNone = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<u32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
>;

pub type CFunctionInfoImplUsizeCTypeInfoBuilderNumberBool = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<usize, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsU32Bool_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsValueBool_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplVoidCTypeInfoBuilderNumber = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Ptr<rt::c_void>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImplF64CTypeInfoBuilder<ArgBuilders3> {
    pub base: CFunctionInfo,
    pub arg_info_storage: [CTypeInfo; 5],
    pub _of: PhantomData<ArgBuilders3>,
}

rt::derives!([ArgBuilders3: Copy] CFunctionInfoImplF64CTypeInfoBuilder<ArgBuilders3>, base: CFunctionInfo);

pub type CFunctionInfoImplF64NumberFastOneByteString = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsF64Number = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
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

pub type CFunctionInfoImplU32CTypeInfoBuilderF64Number = CFunctionInfoImplCTypeInfoBuilderObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplU32CTypeInfoBuilderObjectNumber = CFunctionInfoImplCTypeInfoBuilderI32<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsObjectNumber = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsValueF64_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplF32NumberFastOneByteString = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsF32Number = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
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

pub type CFunctionInfoImplI32FastOneByteStringNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplI32CTypeInfoBuilderObjectNumber = CFunctionInfoImplCTypeInfoBuilderI32<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilderNone<i32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilderNone<u32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionInfoImplI32CTypeInfoBuilderI32Number = CFunctionInfoImplCTypeInfoBuilderObject<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplI32CTypeInfoBuilderObjectNumber_2 = CFunctionInfoImplCTypeInfoBuilderI32<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsNumber = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsI32Number = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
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

pub type CFunctionInfoImplI32FastApiCallbackOptionsNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionInfoImplIsizeNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplIsizeCTypeInfoBuilderNumberIsize = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplU32NumberFastOneByteString = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsU32U32_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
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

pub type CFunctionInfoImplFastApiCallbackOptionsFastOneByteStringNumber =
    CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
        { Int64Representation::Number as u8 },
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<Local<Value>>,
        CTypeInfoBuilder<Ptr<FastOneByteString>>,
    >;

pub type CFunctionInfoImplFastApiCallbackOptionsValueU32_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplUsizeNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplUsizeCTypeInfoBuilderNumberUsize = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplVoidPtrNumberFastOneByteString = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplVoidPtrNumberFastApiCallbackOptions = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsVoidNumber = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<rt::c_void>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsBoolNumber_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplVoidBoolNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<bool>,
>;

pub type CFunctionInfoImplObjectCTypeInfoBuilderNumber = CFunctionInfoImplCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionInfoImplVoidFastOneByteStringNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsF64Number_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilderNone<f64, { c_type_info_flags::IS_RESTRICTED_BIT }>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsF64Number_3 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplVoidF64Number = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsF32Number_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilderNone<f32, { c_type_info_flags::IS_RESTRICTED_BIT }>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsF32Number_3 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplVoidF32Number = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<f32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsI32Number_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplVoidI32Number = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<i32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsIsizeNumber = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplVoidIsizeNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsU32Void_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplVoidU32Number = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsUsizeNumber = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplVoidUsizeNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionInfoImplVoidFastApiCallbackOptionsNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionInfoImplFastApiCallbackOptionsObjectNumber_2 =
    CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
        { Int64Representation::Number as u8 },
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<Object>>,
    >;

pub type CFunctionInfoImplFastApiCallbackOptionsValueVoid_2 = CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplVoidValueNumber = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Local<Value>>,
>;

pub type CFunctionInfoImplVoidFastApiCallbackOptionsNumber_2 = CFunctionInfoImpl<
    { Int64Representation::Number as u8 },
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

impl<const REPRESENTATION: u8, T: Copy, U: Copy, ArgBuilders1: Copy>
    CFunctionInfoImplFastApiCallbackOptionsCTypeInfoBuilder<
        REPRESENTATION,
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<Local<U>>,
        ArgBuilders1,
    >
{
    #[inline]
    pub unsafe fn construct<V: Copy, W: Copy, X: Copy>(&self)
    where
        V: Type,
        W: Type,
        ArgBuilders1: Build_5<X>,
    {
        CFunctionInfo::construct(
            self,
            Ptr::to(&mut CTypeInfoBuilder::<T>::build::<V>()),
            3,
            self.arg_info_storage.p().cast(),
            Int64Representation::from_raw(REPRESENTATION),
        );
        self.m().arg_info_storage = [
            CTypeInfoBuilder::<Local<U>>::build::<W>(),
            <ArgBuilders1 as Build_5<X>>::build(),
            CTypeInfoBuilder::<Ptr<FastApiCallbackOptions>>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

impl<const REPRESENTATION: u8, T: Copy, U: Copy, V: Copy>
    CFunctionInfoImpl<REPRESENTATION, CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, CTypeInfoBuilder<V>>
{
    #[inline]
    pub unsafe fn construct<W: Copy, X: Copy, Y: Copy>(&self)
    where
        W: Type,
        X: Type,
        Y: Type,
    {
        CFunctionInfo::construct(
            self,
            Ptr::to(&mut CTypeInfoBuilder::<T>::build::<W>()),
            2,
            self.arg_info_storage.p().cast(),
            Int64Representation::from_raw(REPRESENTATION),
        );
        self.m().arg_info_storage = [CTypeInfoBuilder::<Local<U>>::build::<X>(), CTypeInfoBuilder::<V>::build::<Y>()];
    }
}

impl<const REPRESENTATION: u8, T: Copy, U: Copy, ArgBuilders2: Copy>
    CFunctionInfoImplCTypeInfoBuilder<REPRESENTATION, CTypeInfoBuilder<T>, CTypeInfoBuilder<U>, ArgBuilders2>
{
    #[inline]
    pub unsafe fn construct<V: Copy, W: Copy, X: Copy>(&self)
    where
        V: Type,
        W: Type,
        ArgBuilders2: Build_5<X>,
    {
        CFunctionInfo::construct(
            self,
            Ptr::to(&mut CTypeInfoBuilder::<T>::build::<V>()),
            4,
            self.arg_info_storage.p().cast(),
            Int64Representation::from_raw(REPRESENTATION),
        );
        self.m().arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<U>::build::<W>(),
            <ArgBuilders2 as Build_5<X>>::build(),
            CTypeInfoBuilder::<Ptr<FastApiCallbackOptions>>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

impl<const REPRESENTATION: u8, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    CFunctionInfoImplCTypeInfoBuilderObject<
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
    pub unsafe fn construct<Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, T2_4: Copy, T2_5: Copy>(&self)
    where
        Z: Type,
        T2: Type,
        T2_2: Type,
        T2_3: Type,
        T2_4: Type,
        T2_5: Type,
    {
        CFunctionInfo::construct(
            self,
            Ptr::to(&mut CTypeInfoBuilder::<T>::build::<Z>()),
            8,
            self.arg_info_storage.p().cast(),
            Int64Representation::from_raw(REPRESENTATION),
        );
        self.m().arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<U>::build::<T2>(),
            CTypeInfoBuilder::<V>::build::<T2_2>(),
            CTypeInfoBuilder::<W>::build::<T2_3>(),
            CTypeInfoBuilder::<X>::build::<T2_4>(),
            CTypeInfoBuilder::<Y>::build::<T2_5>(),
            CTypeInfoBuilder::<Ptr<FastApiCallbackOptions>>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

impl<const REPRESENTATION: u8, T: Copy, U: Copy, ArgBuilders3: Copy, V: Copy, ArgBuilders5: Copy, W: Copy>
    CFunctionInfoImplCTypeInfoBuilderI32<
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
    pub unsafe fn construct<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(&self)
    where
        X: Type,
        Y: Type,
        ArgBuilders3: Build_5<Z>,
        T2: Type,
        ArgBuilders5: Build_5<T2_2>,
        T2_3: Type,
    {
        CFunctionInfo::construct(
            self,
            Ptr::to(&mut CTypeInfoBuilder::<T>::build::<X>()),
            7,
            self.arg_info_storage.p().cast(),
            Int64Representation::from_raw(REPRESENTATION),
        );
        self.m().arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<U>::build::<Y>(),
            <ArgBuilders3 as Build_5<Z>>::build(),
            CTypeInfoBuilder::<V>::build::<T2>(),
            <ArgBuilders5 as Build_5<T2_2>>::build(),
            CTypeInfoBuilder::<W>::build::<T2_3>(),
        ];
    }
}

impl<const REPRESENTATION: u8> CFunctionInfoImplU32CTypeInfoBuilderI32<REPRESENTATION> {
    #[inline]
    pub unsafe fn construct(&self) {
        CFunctionInfo::construct(
            self,
            Ptr::to(&mut CTypeInfoBuilder::<f64>::build::<TypeInfoHelperF64>()),
            6,
            self.arg_info_storage.p().cast(),
            Int64Representation::from_raw(REPRESENTATION),
        );
        self.m().arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<isize>::build::<TypeInfoHelperIsize>(),
            CTypeInfoBuilder::<usize>::build::<TypeInfoHelperUsize>(),
            CTypeInfoBuilder::<Ptr<FastApiCallbackOptions>>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

impl<const REPRESENTATION: u8> CFunctionInfoImplI32CTypeInfoBuilderU32<REPRESENTATION> {
    #[inline]
    pub unsafe fn construct(&self) {
        CFunctionInfo::construct(
            self,
            Ptr::to(&mut CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>()),
            10,
            self.arg_info_storage.p().cast(),
            Int64Representation::from_raw(REPRESENTATION),
        );
        self.m().arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<u32>::build::<TypeInfoHelperU32>(),
            CTypeInfoBuilder::<Ptr<FastApiCallbackOptions>>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

impl<const REPRESENTATION: u8> CFunctionInfoImplObject<REPRESENTATION> {
    #[inline]
    pub unsafe fn construct(&self) {
        CFunctionInfo::construct(
            self,
            Ptr::to(&mut CTypeInfoBuilder::<i32>::build::<TypeInfoHelperI32>()),
            1,
            self.arg_info_storage.p().cast(),
            Int64Representation::from_raw(REPRESENTATION),
        );
        self.m().arg_info_storage = [CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>()];
    }
}

impl<T: Copy> CFunctionInfoImplF64CTypeInfoBuilder<CTypeInfoBuilderNone<T, { c_type_info_flags::CLAMP_BIT }>> {
    #[inline]
    pub unsafe fn construct<U: Copy>(&self)
    where
        U: Type,
    {
        CFunctionInfo::construct(
            self,
            Ptr::to(&mut CTypeInfoBuilder::<f64>::build::<TypeInfoHelperF64>()),
            5,
            self.arg_info_storage.p().cast(),
            Int64Representation::Number,
        );
        self.m().arg_info_storage = [
            CTypeInfoBuilder::<Local<Object>>::build::<TypeInfoHelperObject>(),
            CTypeInfoBuilder::<bool>::build::<TypeInfoHelperBool>(),
            CTypeInfoBuilder::<f64>::build::<TypeInfoHelperF64>(),
            CTypeInfoBuilderNone::<T, { c_type_info_flags::CLAMP_BIT }>::build::<U>(),
            CTypeInfoBuilder::<Ptr<FastApiCallbackOptions>>::build::<TypeInfoHelperFastApiCallbackOptions>(),
        ];
    }
}

pub trait Build_5<T>: Sized {
    unsafe fn build() -> CTypeInfo;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperBool {
    pub _empty: u8,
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

rt::forward!(TypeInfoHelperBool as Type: type_() -> CTypeInfoType = Self::type_);
rt::forward!(TypeInfoHelperF64 as Type: type_() -> CTypeInfoType = Self::type_);
rt::forward!(TypeInfoHelperF32 as Type: type_() -> CTypeInfoType = Self::type_);
rt::forward!(TypeInfoHelperI32 as Type: type_() -> CTypeInfoType = Self::type_);
rt::forward!(TypeInfoHelperIsize as Type: type_() -> CTypeInfoType = Self::type_);
rt::forward!(TypeInfoHelperU32 as Type: type_() -> CTypeInfoType = Self::type_);
rt::forward!(TypeInfoHelperUsize as Type: type_() -> CTypeInfoType = Self::type_);
rt::forward!(TypeInfoHelperObject as Type: type_() -> CTypeInfoType = Self::type_);
rt::forward!(TypeInfoHelperValue as Type: type_() -> CTypeInfoType = Self::type_);
rt::forward!(TypeInfoHelperVoidPtr as Type: type_() -> CTypeInfoType = Self::type_);
rt::forward!(TypeInfoHelperVoid as Type: type_() -> CTypeInfoType = Self::type_);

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

rt::forward!(TypeInfoHelperFastApiCallbackOptions as Type: type_() -> CTypeInfoType = Self::type_);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInfoHelperFastOneByteString {
    pub _empty: u8,
}

impl TypeInfoHelperFastOneByteString {
    #[inline]
    pub unsafe fn type_() -> CTypeInfoType { c_type_info_type::SEQ_ONE_BYTE_STRING }
}

rt::forward!(TypeInfoHelperFastOneByteString as Type: type_() -> CTypeInfoType = Self::type_);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilderNone<T, const FLAGS1: u8> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> CTypeInfoBuilder<T> {
    #[inline]
    pub unsafe fn build<U: Copy>() -> CTypeInfo
    where
        U: Type,
    {
        let flags = c_type_info_flags::NONE;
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
        let flags = FLAGS1;
        // Return the same type with the merged flags.
        CTypeInfo::new(<U as Type>::type_(), flags)
    }
}

pub trait Type: Sized {
    unsafe fn type_() -> CTypeInfoType;
}

impl<T: Copy, U: Copy> Build_5<U> for CTypeInfoBuilder<T>
where
    U: Type,
{
    #[inline(always)]
    unsafe fn build() -> CTypeInfo { CTypeInfoBuilder::<T>::build::<U>() }
}

impl<T: Copy, const FLAGS1: u8, U: Copy> Build_5<U> for CTypeInfoBuilderNone<T, FLAGS1>
where
    U: Type,
{
    #[inline(always)]
    unsafe fn build() -> CTypeInfo { CTypeInfoBuilderNone::<T, FLAGS1>::build::<U>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<RetBuilder, ArgBuilders0, ArgBuilders1> {
    pub fn_: Ptr<rt::c_void>,
    pub _of: PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolBool =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<bool>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<bool>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction<RetBuilder, ArgBuilders0, ArgBuilders1> {
    pub fn_: Ptr<rt::c_void>,
    pub _of: PhantomData<(RetBuilder, ArgBuilders0, ArgBuilders1)>,
}

pub type CFunctionBuilderWithFunctionBoolBool =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<bool>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<bool>>;

pub type CFunctionBuilderWithFunctionBoolFastOneByteString = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionCTypeInfoBuilder<RetBuilder, ArgBuilders1, ArgBuilders2> {
    pub fn_: Ptr<rt::c_void>,
    pub _of: PhantomData<(RetBuilder, ArgBuilders1, ArgBuilders2)>,
}

pub type CFunctionBuilderWithFunctionI32CTypeInfoBuilderNone = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<i32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
>;

pub type CFunctionBuilderWithFunctionI32CTypeInfoBuilderFastApiCallbackOptions =
    CFunctionBuilderWithFunctionCTypeInfoBuilder<CTypeInfoBuilder<bool>, CTypeInfoBuilder<f64>, CTypeInfoBuilder<i32>>;

pub type CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderBoolNone = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<isize, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
>;

pub type CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderBoolFastApiCallbackOptions =
    CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<bool>,
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<isize>,
    >;

pub type CFunctionBuilderWithFunctionU32CTypeInfoBuilderNone = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<u32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
>;

pub type CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsBool =
    CFunctionBuilderWithFunctionCTypeInfoBuilder<CTypeInfoBuilder<bool>, CTypeInfoBuilder<f64>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderBoolNone = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilderNone<usize, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
>;

pub type CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderBoolFastApiCallbackOptions =
    CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<bool>,
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<usize>,
    >;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Bool =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<bool>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<u32>,
    >;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsValueBool =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<bool>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<Value>>,
    >;

pub type CFunctionBuilderWithFunctionVoidCTypeInfoBuilder = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<bool>,
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Ptr<rt::c_void>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionF64CTypeInfoBuilder<ArgBuilders3> {
    pub fn_: Ptr<rt::c_void>,
    pub _of: PhantomData<ArgBuilders3>,
}

pub type CFunctionBuilderWithFunctionF64FastOneByteString = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsF64F64 =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<f64>,
    >;

pub type CFunctionBuilderWithFunctionF64F64 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<f64>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f64>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionCTypeInfoBuilderObject<
    RetBuilder,
    ArgBuilders2,
    ArgBuilders3,
    ArgBuilders4,
    ArgBuilders5,
    ArgBuilders6,
> {
    pub fn_: Ptr<rt::c_void>,
    pub _of: PhantomData<(RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6)>,
}

pub type CFunctionBuilderWithFunctionU32CTypeInfoBuilderF64 = CFunctionBuilderWithFunctionCTypeInfoBuilderObject<
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<f64>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
    RetBuilder,
    ArgBuilders2,
    ArgBuilders3,
    ArgBuilders4,
    ArgBuilders5,
    ArgBuilders6,
> {
    pub fn_: Ptr<rt::c_void>,
    pub _of: PhantomData<(RetBuilder, ArgBuilders2, ArgBuilders3, ArgBuilders4, ArgBuilders5, ArgBuilders6)>,
}

pub type CFunctionBuilderWithFunctionU32CTypeInfoBuilderObject = CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
    CTypeInfoBuilder<f64>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<f64>,
>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectF64 =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<Object>>,
    >;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsValueF64 =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<Value>>,
    >;

pub type CFunctionBuilderWithFunctionF32FastOneByteString = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<f32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsF32F32 =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<f32>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<f32>,
    >;

pub type CFunctionBuilderWithFunctionF32F32 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<f32>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f32>>;

pub type CFunctionBuilderWithFunctionI32FastOneByteString = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionBuilderWithFunctionI32CTypeInfoBuilderObjectNone = CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilderNone<i32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilderNone<u32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionBuilderWithFunctionI32CTypeInfoBuilderObjectFastApiCallbackOptions =
    CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilderNone<i32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
    >;

pub type CFunctionBuilderWithFunctionI32CTypeInfoBuilderI32 = CFunctionBuilderWithFunctionCTypeInfoBuilderObject<
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
>;

pub type CFunctionBuilderWithFunctionI32CTypeInfoBuilderObject = CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsI32 =
    CFunctionBuilderWithFunctionCTypeInfoBuilder<CTypeInfoBuilder<i32>, CTypeInfoBuilder<i32>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsI32I32 =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<i32>,
    >;

pub type CFunctionBuilderWithFunctionI32I32 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<i32>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<i32>>;

pub type CFunctionBuilderWithFunctionI32FastApiCallbackOptions = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<i32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionBuilderWithFunctionIsize = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<isize>,
    CTypeInfoBuilder<isize>,
>;

pub type CFunctionBuilderWithFunctionU32FastOneByteString = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<u32>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsU32U32 =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<u32>,
    >;

pub type CFunctionBuilderWithFunctionU32U32 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<u32>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsFastOneByteString =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<Local<Value>>,
        CTypeInfoBuilder<Ptr<FastOneByteString>>,
    >;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsValueU32 =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<Local<Value>>,
        CTypeInfoBuilder<Local<Value>>,
    >;

pub type CFunctionBuilderWithFunctionUsize = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<usize>,
    CTypeInfoBuilder<usize>,
>;

pub type CFunctionBuilderWithFunctionVoidPtrFastOneByteString = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionBuilderWithFunctionVoidPtrFastApiCallbackOptions = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<Ptr<rt::c_void>>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsVoid =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<Ptr<rt::c_void>>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Ptr<rt::c_void>>,
    >;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolVoid =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<bool>,
    >;

pub type CFunctionBuilderWithFunctionVoidBool =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<bool>>;

pub type CFunctionBuilderWithFunctionObjectCTypeInfoBuilder = CFunctionBuilderWithFunctionCTypeInfoBuilder<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
    CTypeInfoBuilder<Local<Object>>,
>;

pub type CFunctionBuilderWithFunctionVoidFastOneByteString = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastOneByteString>>,
>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilderNone<f64, { c_type_info_flags::IS_RESTRICTED_BIT }>,
    >;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void_2 =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<f64>,
    >;

pub type CFunctionBuilderWithFunctionVoidF64 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f64>>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilderNone<f32, { c_type_info_flags::IS_RESTRICTED_BIT }>,
    >;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void_2 =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<f32>,
    >;

pub type CFunctionBuilderWithFunctionVoidF32 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f32>>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<i32>,
    >;

pub type CFunctionBuilderWithFunctionVoidI32 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<i32>>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsIsize =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<isize>,
    >;

pub type CFunctionBuilderWithFunctionVoidIsize =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<isize>>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Void =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<u32>,
    >;

pub type CFunctionBuilderWithFunctionVoidU32 =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<u32>>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsUsize =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<usize>,
    >;

pub type CFunctionBuilderWithFunctionVoidUsize =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<usize>>;

pub type CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsObject = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Object>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectVoid =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<Object>>,
    >;

pub type CFunctionBuilderWithFunctionFastApiCallbackOptionsValueVoid =
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<Value>>,
    >;

pub type CFunctionBuilderWithFunctionVoidValue =
    CFunctionBuilderWithFunction<CTypeInfoBuilder<()>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<Local<Value>>>;

pub type CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsValue = CFunctionBuilderWithFunction<
    CTypeInfoBuilder<()>,
    CTypeInfoBuilder<Local<Value>>,
    CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
>;

impl<T: Copy, U: Copy, ArgBuilders1: Copy>
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<Local<U>>,
        ArgBuilders1,
    >
{
    #[inline]
    pub unsafe fn new(fn_: Ptr<rt::c_void>) -> Self { Self { fn_, _of: PhantomData } }
}

impl<T: Copy, U: Copy, V: Copy>
    CFunctionBuilderWithFunction<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, CTypeInfoBuilder<V>>
{
    #[inline]
    pub unsafe fn new(fn_: Ptr<rt::c_void>) -> Self { Self { fn_, _of: PhantomData } }
}

impl<T: Copy, U: Copy, ArgBuilders2: Copy>
    CFunctionBuilderWithFunctionCTypeInfoBuilder<CTypeInfoBuilder<T>, CTypeInfoBuilder<U>, ArgBuilders2>
{
    #[inline]
    pub unsafe fn new(fn_: Ptr<rt::c_void>) -> Self { Self { fn_, _of: PhantomData } }
}

impl<ArgBuilders3: Copy> CFunctionBuilderWithFunctionF64CTypeInfoBuilder<ArgBuilders3> {
    #[inline]
    pub unsafe fn new(fn_: Ptr<rt::c_void>) -> Self { Self { fn_, _of: PhantomData } }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    CFunctionBuilderWithFunctionCTypeInfoBuilderObject<
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<U>,
        CTypeInfoBuilder<V>,
        CTypeInfoBuilder<W>,
        CTypeInfoBuilder<X>,
        CTypeInfoBuilder<Y>,
    >
{
    #[inline]
    pub unsafe fn new(fn_: Ptr<rt::c_void>) -> Self { Self { fn_, _of: PhantomData } }
}

impl<T: Copy, U: Copy, ArgBuilders3: Copy, V: Copy, ArgBuilders5: Copy, W: Copy>
    CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<U>,
        ArgBuilders3,
        CTypeInfoBuilder<V>,
        ArgBuilders5,
        CTypeInfoBuilder<W>,
    >
{
    #[inline]
    pub unsafe fn new(fn_: Ptr<rt::c_void>) -> Self { Self { fn_, _of: PhantomData } }
}

impl<T: Copy>
    CFunctionBuilderWithFunctionCTypeInfoBuilder<CTypeInfoBuilder<bool>, CTypeInfoBuilder<f64>, CTypeInfoBuilder<T>>
{
    #[inline]
    pub unsafe fn arg(
        &self,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<bool>,
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilderNone<T, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
    > {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        self.arg_impl(rt::zeroed!(integer_sequence_4<usize>))
    }

    /// Return a copy of the CFunctionBuilder, but merges the Flags on
    /// ArgBuilder index N with the new Flags passed in the template parameter
    /// pack.
    #[inline]
    pub unsafe fn arg_impl(
        &self,
        p1: integer_sequence_4<usize>,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<bool>,
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilderNone<T, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
    > {
        CFunctionBuilderWithFunctionCTypeInfoBuilder::<
            CTypeInfoBuilder<bool>,
            CTypeInfoBuilder<f64>,
            CTypeInfoBuilderNone<T, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
        >::new(self.fn_)
    }
}

impl<T: Copy> CFunctionBuilderWithFunctionF64CTypeInfoBuilder<CTypeInfoBuilder<T>> {
    #[inline]
    pub unsafe fn arg(
        &self,
    ) -> CFunctionBuilderWithFunctionF64CTypeInfoBuilder<CTypeInfoBuilderNone<T, { c_type_info_flags::CLAMP_BIT }>>
    {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        self.arg_impl(rt::zeroed!(integer_sequence_5<usize>))
    }

    #[inline]
    pub unsafe fn arg_impl(
        &self,
        p1: integer_sequence_5<usize>,
    ) -> CFunctionBuilderWithFunctionF64CTypeInfoBuilder<CTypeInfoBuilderNone<T, { c_type_info_flags::CLAMP_BIT }>>
    {
        CFunctionBuilderWithFunctionF64CTypeInfoBuilder::<CTypeInfoBuilderNone<T, { c_type_info_flags::CLAMP_BIT }>>::new(self.fn_)
    }
}

impl<ArgBuilders3: Copy>
    CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        ArgBuilders3,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<u32>,
        CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
    >
{
    #[inline]
    pub unsafe fn arg<T: Copy>(
        &self,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilderNone<i32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
        CTypeInfoBuilder<u32>,
        T,
        CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
    > {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        self.arg_impl::<T>(rt::zeroed!(integer_sequence_7<usize>))
    }

    #[inline]
    pub unsafe fn arg_impl<T: Copy>(
        &self,
        p1: integer_sequence_7<usize>,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilder<i32>,
        CTypeInfoBuilderNone<i32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
        CTypeInfoBuilder<u32>,
        T,
        CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
    > {
        CFunctionBuilderWithFunctionCTypeInfoBuilderI32::<
            CTypeInfoBuilder<i32>,
            CTypeInfoBuilder<i32>,
            CTypeInfoBuilderNone<i32, { c_type_info_flags::ENFORCE_RANGE_BIT }>,
            CTypeInfoBuilder<u32>,
            T,
            CTypeInfoBuilder<Ptr<FastApiCallbackOptions>>,
        >::new(self.fn_)
    }
}

impl<T: Copy>
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<T>,
    >
{
    #[inline]
    pub unsafe fn arg(
        &self,
    ) -> CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilderNone<T, { c_type_info_flags::IS_RESTRICTED_BIT }>,
    > {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        self.arg_impl(rt::zeroed!(integer_sequence_3<usize>))
    }

    #[inline]
    pub unsafe fn arg_impl(
        &self,
        p1: integer_sequence_3<usize>,
    ) -> CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<()>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilderNone<T, { c_type_info_flags::IS_RESTRICTED_BIT }>,
    > {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder::<
            CTypeInfoBuilder<()>,
            CTypeInfoBuilder<Local<Object>>,
            CTypeInfoBuilderNone<T, { c_type_info_flags::IS_RESTRICTED_BIT }>,
        >::new(self.fn_)
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void {
    #[inline]
    pub unsafe fn build_i32_bigint(&self) -> CFunction {
        if BUILD_INSTANCE_BIGINT_GUARD.begin() {
            BUILD_INSTANCE_BIGINT.p().construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperI32>();
            BUILD_INSTANCE_BIGINT_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_BIGINT.p().cast()));
        *v
    }

    #[inline]
    pub unsafe fn build_i32_number(&self) -> CFunction {
        if BUILD_INSTANCE_NUMBER_GUARD.begin() {
            BUILD_INSTANCE_NUMBER.p().construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperI32>();
            BUILD_INSTANCE_NUMBER_GUARD.end();
        }
        rt::local!(v = CFunction::construct(self.fn_, BUILD_INSTANCE_NUMBER.p().cast()));
        *v
    }
}

pub static BUILD_INSTANCE_BIGINT: rt::Global<CFunctionInfoImplFastApiCallbackOptionsI32BigInt_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_NUMBER: rt::Global<CFunctionInfoImplFastApiCallbackOptionsI32Number_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl<T: Copy, U: Copy, ArgBuilders1: Copy> New
    for CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<Local<U>>,
        ArgBuilders1,
    >
{
    #[inline(always)]
    unsafe fn new(fn_: Ptr<rt::c_void>) -> Self {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder::<
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<Local<U>>,
            ArgBuilders1,
        >::new(fn_)
    }
}

impl<T: Copy, U: Copy, V: Copy> New
    for CFunctionBuilderWithFunction<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, CTypeInfoBuilder<V>>
{
    #[inline(always)]
    unsafe fn new(fn_: Ptr<rt::c_void>) -> Self {
        CFunctionBuilderWithFunction::<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<U>>, CTypeInfoBuilder<V>>::new(fn_)
    }
}

impl<T: Copy, U: Copy, ArgBuilders2: Copy> New
    for CFunctionBuilderWithFunctionCTypeInfoBuilder<CTypeInfoBuilder<T>, CTypeInfoBuilder<U>, ArgBuilders2>
{
    #[inline(always)]
    unsafe fn new(fn_: Ptr<rt::c_void>) -> Self {
        CFunctionBuilderWithFunctionCTypeInfoBuilder::<CTypeInfoBuilder<T>, CTypeInfoBuilder<U>, ArgBuilders2>::new(fn_)
    }
}

#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionObject as New: new(fn_: Ptr<rt::c_void>) -> Self = Self::new);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolBool as Build_3: build(&self) -> CFunction = Self::build_bool_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolBool as Build_4: build(&self) -> CFunction = Self::build_bool_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionBoolBool as Build: build(&self) -> CFunction = Self::build_bool_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionBoolBool as Build_2: build(&self) -> CFunction = Self::build_bool_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionBoolFastOneByteString as Build: build(&self) -> CFunction = Self::build_fast_one_byte_string_bool_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionBoolFastOneByteString as Build_2: build(&self) -> CFunction = Self::build_fast_one_byte_string_bool_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Bool as Build_3: build(&self) -> CFunction = Self::build_u32_bool_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Bool as Build_4: build(&self) -> CFunction = Self::build_u32_bool_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsValueBool as Build_3: build(&self) -> CFunction = Self::build_value_bool_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsValueBool as Build_4: build(&self) -> CFunction = Self::build_value_bool_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionVoidCTypeInfoBuilder as Build_10: build(&self) -> CFunction = Self::build_void_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionVoidCTypeInfoBuilder as Build_11: build(&self) -> CFunction = Self::build_void_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionF64FastOneByteString as Build_6: build(&self) -> CFunction = Self::build_fast_one_byte_string_f64_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionF64FastOneByteString as Build_7: build(&self) -> CFunction = Self::build_fast_one_byte_string_f64_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsF64F64 as Build_8: build(&self) -> CFunction = Self::build_f64_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsF64F64 as Build_9: build(&self) -> CFunction = Self::build_f64_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionF64F64 as Build_6: build(&self) -> CFunction = Self::build_f64_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionF64F64 as Build_7: build(&self) -> CFunction = Self::build_f64_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionU32CTypeInfoBuilderF64 as Build_12: build(&self) -> CFunction = Self::build_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionU32CTypeInfoBuilderF64 as Build_13: build(&self) -> CFunction = Self::build_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionU32CTypeInfoBuilderObject as Build_14: build(&self) -> CFunction = Self::build_usize_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionU32CTypeInfoBuilderObject as Build_15: build(&self) -> CFunction = Self::build_usize_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectF64 as Build_8: build(&self) -> CFunction = Self::build_object_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectF64 as Build_9: build(&self) -> CFunction = Self::build_object_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsValueF64 as Build_8: build(&self) -> CFunction = Self::build_value_f64_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsValueF64 as Build_9: build(&self) -> CFunction = Self::build_value_f64_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionF32FastOneByteString as Build_6: build(&self) -> CFunction = Self::build_fast_one_byte_string_f32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionF32FastOneByteString as Build_7: build(&self) -> CFunction = Self::build_fast_one_byte_string_f32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsF32F32 as Build_8: build(&self) -> CFunction = Self::build_f32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsF32F32 as Build_9: build(&self) -> CFunction = Self::build_f32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionF32F32 as Build_6: build(&self) -> CFunction = Self::build_f32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionF32F32 as Build_7: build(&self) -> CFunction = Self::build_f32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionI32FastOneByteString as Build: build(&self) -> CFunction = Self::build_fast_one_byte_string_i32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionI32FastOneByteString as Build_2: build(&self) -> CFunction = Self::build_fast_one_byte_string_i32_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionI32CTypeInfoBuilderI32 as Build_12: build(&self) -> CFunction = Self::build_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionI32CTypeInfoBuilderI32 as Build_13: build(&self) -> CFunction = Self::build_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionI32CTypeInfoBuilderObject as Build_14: build(&self) -> CFunction = Self::build_u32_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionI32CTypeInfoBuilderObject as Build_15: build(&self) -> CFunction = Self::build_u32_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsI32 as Build_10: build(&self) -> CFunction = Self::build_i32_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsI32 as Build_11: build(&self) -> CFunction = Self::build_i32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsI32I32 as Build_3: build(&self) -> CFunction = Self::build_i32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsI32I32 as Build_4: build(&self) -> CFunction = Self::build_i32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionI32I32 as Build: build(&self) -> CFunction = Self::build_i32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionI32I32 as Build_2: build(&self) -> CFunction = Self::build_i32_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionI32FastApiCallbackOptions as Build: build(&self) -> CFunction = Self::build_fast_api_callback_options_i32_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionI32FastApiCallbackOptions as Build_2: build(&self) -> CFunction = Self::build_fast_api_callback_options_i32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionIsize as Build: build(&self) -> CFunction = Self::build_fast_one_byte_string_isize_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionIsize as Build_2: build(&self) -> CFunction = Self::build_fast_one_byte_string_isize_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionU32FastOneByteString as Build: build(&self) -> CFunction = Self::build_fast_one_byte_string_u32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionU32FastOneByteString as Build_2: build(&self) -> CFunction = Self::build_fast_one_byte_string_u32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsU32U32 as Build_3: build(&self) -> CFunction = Self::build_u32_u32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsU32U32 as Build_4: build(&self) -> CFunction = Self::build_u32_u32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionU32U32 as Build: build(&self) -> CFunction = Self::build_u32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionU32U32 as Build_2: build(&self) -> CFunction = Self::build_u32_number);
#[cfg(feature = "benchmarks")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsFastOneByteString as Build_3: build(&self) -> CFunction = Self::build_fast_one_byte_string_bigint);
#[cfg(feature = "benchmarks")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsFastOneByteString as Build_4: build(&self) -> CFunction = Self::build_fast_one_byte_string_number);
#[cfg(feature = "benchmarks")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsValueU32 as Build_3: build(&self) -> CFunction = Self::build_value_u32_bigint);
#[cfg(feature = "benchmarks")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsValueU32 as Build_4: build(&self) -> CFunction = Self::build_value_u32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionUsize as Build: build(&self) -> CFunction = Self::build_fast_one_byte_string_usize_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionUsize as Build_2: build(&self) -> CFunction = Self::build_fast_one_byte_string_usize_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidPtrFastOneByteString as Build: build(&self) -> CFunction = Self::build_fast_one_byte_string_void_ptr_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidPtrFastOneByteString as Build_2: build(&self) -> CFunction = Self::build_fast_one_byte_string_void_ptr_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionVoidPtrFastApiCallbackOptions as Build: build(&self) -> CFunction = Self::build_fast_api_callback_options_void_ptr_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionVoidPtrFastApiCallbackOptions as Build_2: build(&self) -> CFunction = Self::build_fast_api_callback_options_void_ptr_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsVoid as Build_3: build(&self) -> CFunction = Self::build_void_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsVoid as Build_4: build(&self) -> CFunction = Self::build_void_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolVoid as Build_3: build(&self) -> CFunction = Self::build_bool_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsBoolVoid as Build_4: build(&self) -> CFunction = Self::build_bool_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidBool as Build: build(&self) -> CFunction = Self::build_bool_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidBool as Build_2: build(&self) -> CFunction = Self::build_bool_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionObjectCTypeInfoBuilder as Build_10: build(&self) -> CFunction = Self::build_fast_one_byte_string_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionObjectCTypeInfoBuilder as Build_11: build(&self) -> CFunction = Self::build_fast_one_byte_string_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidFastOneByteString as Build: build(&self) -> CFunction = Self::build_fast_one_byte_string_void_c_type_info_builder_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidFastOneByteString as Build_2: build(&self) -> CFunction = Self::build_fast_one_byte_string_void_c_type_info_builder_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void_2 as Build_8: build(&self) -> CFunction = Self::build_f64_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void_2 as Build_9: build(&self) -> CFunction = Self::build_f64_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidF64 as Build_6: build(&self) -> CFunction = Self::build_f64_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidF64 as Build_7: build(&self) -> CFunction = Self::build_f64_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void_2 as Build_8: build(&self) -> CFunction = Self::build_f32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void_2 as Build_9: build(&self) -> CFunction = Self::build_f32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidF32 as Build_6: build(&self) -> CFunction = Self::build_f32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidF32 as Build_7: build(&self) -> CFunction = Self::build_f32_number);
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void as Build_3: build(&self) -> CFunction = Self::build_i32_bigint);
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void as Build_4: build(&self) -> CFunction = Self::build_i32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidI32 as Build: build(&self) -> CFunction = Self::build_i32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidI32 as Build_2: build(&self) -> CFunction = Self::build_i32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsIsize as Build_3: build(&self) -> CFunction = Self::build_isize_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsIsize as Build_4: build(&self) -> CFunction = Self::build_isize_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidIsize as Build: build(&self) -> CFunction = Self::build_isize_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidIsize as Build_2: build(&self) -> CFunction = Self::build_isize_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Void as Build_3: build(&self) -> CFunction = Self::build_u32_void_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Void as Build_4: build(&self) -> CFunction = Self::build_u32_void_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidU32 as Build: build(&self) -> CFunction = Self::build_u32_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidU32 as Build_2: build(&self) -> CFunction = Self::build_u32_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsUsize as Build_3: build(&self) -> CFunction = Self::build_usize_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsUsize as Build_4: build(&self) -> CFunction = Self::build_usize_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidUsize as Build: build(&self) -> CFunction = Self::build_usize_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidUsize as Build_2: build(&self) -> CFunction = Self::build_usize_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsObject as Build: build(&self) -> CFunction = Self::build_fast_api_callback_options_void_c_type_info_builder_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsObject as Build_2: build(&self) -> CFunction = Self::build_fast_api_callback_options_void_c_type_info_builder_number);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectVoid as Build_3: build(&self) -> CFunction = Self::build_object_bigint);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectVoid as Build_4: build(&self) -> CFunction = Self::build_object_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsValueVoid as Build_3: build(&self) -> CFunction = Self::build_value_void_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionFastApiCallbackOptionsValueVoid as Build_4: build(&self) -> CFunction = Self::build_value_void_number);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidValue as Build: build(&self) -> CFunction = Self::build_value_bigint);
#[cfg(feature = "cctest")]
rt::forward!(CFunctionBuilderWithFunctionVoidValue as Build_2: build(&self) -> CFunction = Self::build_value_number);
#[cfg(feature = "benchmarks")]
rt::forward!(CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsValue as Build: build(&self) -> CFunction = Self::build_fast_api_callback_options_void_c_type_info_builder_bigint);
#[cfg(feature = "benchmarks")]
rt::forward!(CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsValue as Build_2: build(&self) -> CFunction = Self::build_fast_api_callback_options_void_c_type_info_builder_number);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilder {
    pub _empty: u8,
}

impl CFunctionBuilder {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn fn_<T: Copy, U: Copy>(&self, fn_: Option<T>) -> U
    where
        U: New,
    {
        <U as New>::new(Ptr::new(rt::fn_address(fn_) as *mut rt::c_void))
    }

    #[inline]
    pub unsafe fn fn_f64<Args2: Copy>(
        &self,
        fn_: Option<unsafe fn(usize, f64, Args2, *mut FastApiCallbackOptions) -> bool>,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilder<
        CTypeInfoBuilder<bool>,
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<Args2>,
    > {
        CFunctionBuilderWithFunctionCTypeInfoBuilder::new(Ptr::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(4, 0b10, false),
        ) as *mut rt::c_void))
    }

    #[inline]
    pub unsafe fn fn_bool<Args3: Copy>(
        &self,
        fn_: Option<unsafe fn(usize, bool, f64, Args3, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunctionF64CTypeInfoBuilder<CTypeInfoBuilder<Args3>> {
        CFunctionBuilderWithFunctionF64CTypeInfoBuilder::new(Ptr::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(5, 0b100, true),
        ) as *mut rt::c_void))
    }

    #[inline]
    pub unsafe fn fn_fast_one_byte_string<R: Copy>(
        &self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> R>,
    ) -> CFunctionBuilderWithFunction<
        CTypeInfoBuilder<R>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Ptr<FastOneByteString>>,
    > {
        CFunctionBuilderWithFunction::new(Ptr::new(
            rt::fn_address_with(fn_, rt::Signature::new(2, 0, true)) as *mut rt::c_void
        ))
    }

    #[inline]
    pub unsafe fn fn_fast_api_callback_options<R: Copy, Args1: Copy, const N: bool>(
        &self,
        fn_: Option<unsafe fn(usize, Args1, *mut FastApiCallbackOptions) -> R>,
    ) -> CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<R>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Args1>,
    > {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder::new(Ptr::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(3, 0b10, N),
        ) as *mut rt::c_void))
    }

    #[inline]
    pub unsafe fn fn_fn<R: Copy, Args1: Copy, const N: bool>(
        &self,
        fn_: Option<unsafe fn(usize, Args1) -> R>,
    ) -> CFunctionBuilderWithFunction<CTypeInfoBuilder<R>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<Args1>>
    {
        CFunctionBuilderWithFunction::new(Ptr::new(
            rt::fn_address_with(fn_, rt::Signature::new(2, 0b10, N)) as *mut rt::c_void
        ))
    }

    #[inline]
    pub unsafe fn fn_local<T: Copy>(
        &self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<T>>,
    > {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder::new(Ptr::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(3, 0, true),
        ) as *mut rt::c_void))
    }
}

pub trait New: Sized {
    unsafe fn new(fn_: Ptr<rt::c_void>) -> Self;
}

impl<R: Copy> Fn__2<*const FastOneByteString, R, Ptr<FastOneByteString>, false> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        &self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> R>,
    ) -> CFunctionBuilderWithFunction<
        CTypeInfoBuilder<R>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Ptr<FastOneByteString>>,
    > {
        CFunctionBuilder::fn_fast_one_byte_string::<R>(self, fn_)
    }
}

impl<T: Copy, const N: bool> Fn_<f64, T, f64, N> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        &self,
        fn_: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> T>,
    ) -> CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<f64>,
    > {
        CFunctionBuilder::fn_fast_api_callback_options::<T, f64, N>(self, fn_)
    }
}

impl<T: Copy, const N: bool> Fn_<f32, T, f32, N> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        &self,
        fn_: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> T>,
    ) -> CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<f32>,
    > {
        CFunctionBuilder::fn_fast_api_callback_options::<T, f32, N>(self, fn_)
    }
}

impl<T: Copy, const N: bool> Fn__2<f64, T, f64, N> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        &self,
        fn_: Option<unsafe fn(usize, f64) -> T>,
    ) -> CFunctionBuilderWithFunction<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f64>> {
        CFunctionBuilder::fn_fn::<T, f64, N>(self, fn_)
    }
}

impl<T: Copy, const N: bool> Fn__2<f32, T, f32, N> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        &self,
        fn_: Option<unsafe fn(usize, f32) -> T>,
    ) -> CFunctionBuilderWithFunction<CTypeInfoBuilder<T>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<f32>> {
        CFunctionBuilder::fn_fn::<T, f32, N>(self, fn_)
    }
}

#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilder as Fn__3<u32, isize, usize, f32, f64, f64>: fn_(&self, fn_: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>) -> CFunctionBuilderWithFunctionU32CTypeInfoBuilderF64 = Self::fn_i32_f64_fast_api_callback_options);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilder as Fn__4<u32, isize, usize, f32, f64, f64, f64>: fn_(&self, fn_: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>) -> CFunctionBuilderWithFunctionU32CTypeInfoBuilderObject = Self::fn_i32_f64_fn);

impl<T: Copy> Fn_<usize, f64, Local<T>, false> for CFunctionBuilder {
    #[inline(always)]
    unsafe fn fn_(
        &self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<f64>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Local<T>>,
    > {
        CFunctionBuilder::fn_local::<T>(self, fn_)
    }
}

#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilder as Fn__3<i32, i32, u32, u32, u32, i32>: fn_(&self, fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>) -> CFunctionBuilderWithFunctionI32CTypeInfoBuilderI32 = Self::fn_i32_u32_fast_api_callback_options);
#[cfg(feature = "shell")]
rt::forward!(CFunctionBuilder as Fn__4<i32, i32, u32, u32, *mut FastApiCallbackOptions, i32, Ptr<FastApiCallbackOptions>>: fn_(&self, fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>) -> CFunctionBuilderWithFunctionI32CTypeInfoBuilderObject = Self::fn_i32_fast_api_callback_options);

pub trait Build_3: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_4: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_2: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_10: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_11: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_6: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_7: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_8: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_9: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_12: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_13: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_14: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Build_15: Sized {
    unsafe fn build(&self) -> CFunction;
}

pub trait Fn__2<T, R, Args1, const N: bool>: Sized {
    unsafe fn fn_(
        &self,
        fn_: Option<unsafe fn(usize, T) -> R>,
    ) -> CFunctionBuilderWithFunction<CTypeInfoBuilder<R>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<Args1>>;
}

pub trait Fn_<T, R, Args1, const N: bool>: Sized {
    unsafe fn fn_(
        &self,
        fn_: Option<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> R>,
    ) -> CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<R>,
        CTypeInfoBuilder<Local<Object>>,
        CTypeInfoBuilder<Args1>,
    >;
}

pub trait Fn__3<Args2, Args3, Args4, Args5, Args6, R>: Sized {
    unsafe fn fn_(
        &self,
        fn_: Option<unsafe fn(usize, i32, Args2, Args3, Args4, Args5, Args6, *mut FastApiCallbackOptions) -> R>,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilderObject<
        CTypeInfoBuilder<R>,
        CTypeInfoBuilder<Args2>,
        CTypeInfoBuilder<Args3>,
        CTypeInfoBuilder<Args4>,
        CTypeInfoBuilder<Args5>,
        CTypeInfoBuilder<Args6>,
    >;
}

pub trait Fn__4<Args2, Args3, Args4, Args5, T, R, Args6>: Sized {
    unsafe fn fn_(
        &self,
        fn_: Option<unsafe fn(usize, i32, Args2, Args3, Args4, Args5, T) -> R>,
    ) -> CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
        CTypeInfoBuilder<R>,
        CTypeInfoBuilder<Args2>,
        CTypeInfoBuilder<Args3>,
        CTypeInfoBuilder<Args4>,
        CTypeInfoBuilder<Args5>,
        CTypeInfoBuilder<Args6>,
    >;
}

impl<T: Copy, U: Copy> CFunctionArgUnwrap<Option<unsafe fn(usize, T) -> U>> {
    pub unsafe fn make<V: Copy, W: Copy, X: Copy>(
        func: Option<unsafe fn(usize, T) -> U>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilderWithFunction<CTypeInfoBuilder<V>, CTypeInfoBuilder<Local<W>>, CTypeInfoBuilder<X>>:
            Build_2 + Build,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunction<CTypeInfoBuilder<V>, CTypeInfoBuilder<Local<W>>, CTypeInfoBuilder<X>> as Build_2>::build(&Ptr::to(&mut Ptr::to(&mut CFunctionBuilder::new()).fn_::<unsafe fn(usize, T) -> U, CFunctionBuilderWithFunction<CTypeInfoBuilder<V>, CTypeInfoBuilder<Local<W>>, CTypeInfoBuilder<X>>>(func)));
        }
        <CFunctionBuilderWithFunction<CTypeInfoBuilder<V>, CTypeInfoBuilder<Local<W>>, CTypeInfoBuilder<X>> as Build>::build(&Ptr::to(&mut Ptr::to(&mut CFunctionBuilder::new()).fn_::<unsafe fn(usize, T) -> U, CFunctionBuilderWithFunction<CTypeInfoBuilder<V>, CTypeInfoBuilder<Local<W>>, CTypeInfoBuilder<X>>>(func)))
    }

    pub unsafe fn make_int64_representation_2<V: Copy, const N: bool>(
        func: Option<unsafe fn(usize, T) -> U>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilder: Fn__2<T, U, V, N>,
        CFunctionBuilderWithFunction<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<V>>:
            Build_7 + Build_6,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunction<
                CTypeInfoBuilder<U>,
                CTypeInfoBuilder<Local<Object>>,
                CTypeInfoBuilder<V>,
            > as Build_7>::build(&Ptr::to(&mut <CFunctionBuilder as Fn__2<T, U, V, N>>::fn_(
                &Ptr::to(&mut CFunctionBuilder::new()),
                func,
            )));
        }
        <CFunctionBuilderWithFunction<CTypeInfoBuilder<U>, CTypeInfoBuilder<Local<Object>>, CTypeInfoBuilder<V>> as Build_6>::build(&Ptr::to(&mut <CFunctionBuilder as Fn__2<T, U, V, N>>::fn_(&Ptr::to(&mut CFunctionBuilder::new()), func)))
    }
}

impl<T: Copy, U: Copy> CFunctionArgUnwrap<Option<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U>> {
    pub unsafe fn make_int64_representation<V: Copy, W: Copy, X: Copy>(
        func: Option<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<Local<W>>,
            CTypeInfoBuilder<X>,
        >: Build_4 + Build_3,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<CTypeInfoBuilder<V>, CTypeInfoBuilder<Local<W>>, CTypeInfoBuilder<X>> as Build_4>::build(&Ptr::to(&mut Ptr::to(&mut CFunctionBuilder::new()).fn_::<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U, CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<CTypeInfoBuilder<V>, CTypeInfoBuilder<Local<W>>, CTypeInfoBuilder<X>>>(func)));
        }
        <CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<CTypeInfoBuilder<V>, CTypeInfoBuilder<Local<W>>, CTypeInfoBuilder<X>> as Build_3>::build(&Ptr::to(&mut Ptr::to(&mut CFunctionBuilder::new()).fn_::<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U, CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<CTypeInfoBuilder<V>, CTypeInfoBuilder<Local<W>>, CTypeInfoBuilder<X>>>(func)))
    }

    pub unsafe fn make_int64_representation_3<V: Copy, const N: bool>(
        func: Option<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilder: Fn_<T, U, V, N>,
        CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<Local<Object>>,
            CTypeInfoBuilder<V>,
        >: Build_9 + Build_8,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
                CTypeInfoBuilder<U>,
                CTypeInfoBuilder<Local<Object>>,
                CTypeInfoBuilder<V>,
            > as Build_9>::build(&Ptr::to(&mut <CFunctionBuilder as Fn_<T, U, V, N>>::fn_(
                &Ptr::to(&mut CFunctionBuilder::new()),
                func,
            )));
        }
        <CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<Local<Object>>,
            CTypeInfoBuilder<V>,
        > as Build_8>::build(&Ptr::to(&mut <CFunctionBuilder as Fn_<T, U, V, N>>::fn_(
            &Ptr::to(&mut CFunctionBuilder::new()),
            func,
        )))
    }
}

impl<T: Copy, U: Copy, V: Copy> CFunctionArgUnwrap<Option<unsafe fn(usize, T, U, *mut FastApiCallbackOptions) -> V>> {
    pub unsafe fn make_int64_representation_4<W: Copy, X: Copy>(
        func: Option<unsafe fn(usize, T, U, *mut FastApiCallbackOptions) -> V>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilderWithFunctionCTypeInfoBuilder<CTypeInfoBuilder<V>, CTypeInfoBuilder<W>, CTypeInfoBuilder<X>>:
            Build_11 + Build_10,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunctionCTypeInfoBuilder<
                CTypeInfoBuilder<V>,
                CTypeInfoBuilder<W>,
                CTypeInfoBuilder<X>,
            > as Build_11>::build(
                &Ptr::to(&mut Ptr::to(&mut CFunctionBuilder::new()).fn_::<unsafe fn(
                    usize,
                    T,
                    U,
                    *mut FastApiCallbackOptions,
                ) -> V, CFunctionBuilderWithFunctionCTypeInfoBuilder<
                    CTypeInfoBuilder<V>,
                    CTypeInfoBuilder<W>,
                    CTypeInfoBuilder<X>,
                >>(func)),
            );
        }
        <CFunctionBuilderWithFunctionCTypeInfoBuilder<CTypeInfoBuilder<V>, CTypeInfoBuilder<W>, CTypeInfoBuilder<X>> as Build_10>::build(&Ptr::to(&mut Ptr::to(&mut CFunctionBuilder::new()).fn_::<unsafe fn(usize, T, U, *mut FastApiCallbackOptions) -> V, CFunctionBuilderWithFunctionCTypeInfoBuilder<CTypeInfoBuilder<V>, CTypeInfoBuilder<W>, CTypeInfoBuilder<X>>>(func)))
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, T, U, V, W, X) -> Y>>
{
    pub unsafe fn make_int64_representation_5<Z: Copy>(
        func: Option<unsafe fn(usize, i32, T, U, V, W, X) -> Y>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilder: Fn__4<T, U, V, W, X, Y, Z>,
        CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
            CTypeInfoBuilder<Y>,
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<W>,
            CTypeInfoBuilder<Z>,
        >: Build_15 + Build_14,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
                CTypeInfoBuilder<Y>,
                CTypeInfoBuilder<T>,
                CTypeInfoBuilder<U>,
                CTypeInfoBuilder<V>,
                CTypeInfoBuilder<W>,
                CTypeInfoBuilder<Z>,
            > as Build_15>::build(&Ptr::to(&mut <CFunctionBuilder as Fn__4<
                T,
                U,
                V,
                W,
                X,
                Y,
                Z,
            >>::fn_(
                &Ptr::to(&mut CFunctionBuilder::new()), func
            )));
        }
        <CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
            CTypeInfoBuilder<Y>,
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<W>,
            CTypeInfoBuilder<Z>,
        > as Build_14>::build(&Ptr::to(&mut <CFunctionBuilder as Fn__4<T, U, V, W, X, Y, Z>>::fn_(
            &Ptr::to(&mut CFunctionBuilder::new()),
            func,
        )))
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    CFunctionArgUnwrap<Option<unsafe fn(usize, i32, T, U, V, W, X, *mut FastApiCallbackOptions) -> Y>>
{
    pub unsafe fn make_int64_representation_6(
        func: Option<unsafe fn(usize, i32, T, U, V, W, X, *mut FastApiCallbackOptions) -> Y>,
        int64_rep: Int64Representation,
    ) -> CFunction
    where
        CFunctionBuilder: Fn__3<T, U, V, W, X, Y>,
        CFunctionBuilderWithFunctionCTypeInfoBuilderObject<
            CTypeInfoBuilder<Y>,
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<W>,
            CTypeInfoBuilder<X>,
        >: Build_13 + Build_12,
    {
        if matches!(int64_rep, Int64Representation::Number) {
            return <CFunctionBuilderWithFunctionCTypeInfoBuilderObject<
                CTypeInfoBuilder<Y>,
                CTypeInfoBuilder<T>,
                CTypeInfoBuilder<U>,
                CTypeInfoBuilder<V>,
                CTypeInfoBuilder<W>,
                CTypeInfoBuilder<X>,
            > as Build_13>::build(&Ptr::to(
                &mut <CFunctionBuilder as Fn__3<T, U, V, W, X, Y>>::fn_(&Ptr::to(&mut CFunctionBuilder::new()), func),
            ));
        }
        <CFunctionBuilderWithFunctionCTypeInfoBuilderObject<
            CTypeInfoBuilder<Y>,
            CTypeInfoBuilder<T>,
            CTypeInfoBuilder<U>,
            CTypeInfoBuilder<V>,
            CTypeInfoBuilder<W>,
            CTypeInfoBuilder<X>,
        > as Build_12>::build(&Ptr::to(&mut <CFunctionBuilder as Fn__3<T, U, V, W, X, Y>>::fn_(
            &Ptr::to(&mut CFunctionBuilder::new()),
            func,
        )))
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Make<unsafe fn(usize, T) -> U, V, W, X>
    for CFunctionArgUnwrap<Option<unsafe fn(usize, T) -> U>>
where
    CFunctionBuilderWithFunction<CTypeInfoBuilder<V>, CTypeInfoBuilder<Local<W>>, CTypeInfoBuilder<X>>: Build_2 + Build,
{
    #[inline(always)]
    unsafe fn make(func: Option<unsafe fn(usize, T) -> U>, int64_rep: Int64Representation) -> CFunction {
        CFunctionArgUnwrap::<Option<unsafe fn(usize, T) -> U>>::make::<V, W, X>(func, int64_rep)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Make<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U, V, W, X>
    for CFunctionArgUnwrap<Option<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U>>
where
    CFunctionBuilderWithFunctionFastApiCallbackOptionsCTypeInfoBuilder<
        CTypeInfoBuilder<V>,
        CTypeInfoBuilder<Local<W>>,
        CTypeInfoBuilder<X>,
    >: Build_4 + Build_3,
{
    #[inline(always)]
    unsafe fn make(
        func: Option<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U>,
        int64_rep: Int64Representation,
    ) -> CFunction {
        CFunctionArgUnwrap::<Option<unsafe fn(usize, T, *mut FastApiCallbackOptions) -> U>>::make_int64_representation::<
            V,
            W,
            X,
        >(func, int64_rep)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    Make<unsafe fn(usize, T, U, *mut FastApiCallbackOptions) -> V, W, X, ()>
    for CFunctionArgUnwrap<Option<unsafe fn(usize, T, U, *mut FastApiCallbackOptions) -> V>>
where
    CFunctionBuilderWithFunctionCTypeInfoBuilder<CTypeInfoBuilder<V>, CTypeInfoBuilder<W>, CTypeInfoBuilder<X>>:
        Build_11 + Build_10,
{
    #[inline(always)]
    unsafe fn make(
        func: Option<unsafe fn(usize, T, U, *mut FastApiCallbackOptions) -> V>,
        int64_rep: Int64Representation,
    ) -> CFunction {
        CFunctionArgUnwrap::<Option<unsafe fn(usize, T, U, *mut FastApiCallbackOptions) -> V>>::make_int64_representation_4::<W, X>(func, int64_rep)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    Make<unsafe fn(usize, i32, T, U, V, W, X) -> Y, Z, (), ()>
    for CFunctionArgUnwrap<Option<unsafe fn(usize, i32, T, U, V, W, X) -> Y>>
where
    CFunctionBuilder: Fn__4<T, U, V, W, X, Y, Z>,
    CFunctionBuilderWithFunctionCTypeInfoBuilderI32<
        CTypeInfoBuilder<Y>,
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<U>,
        CTypeInfoBuilder<V>,
        CTypeInfoBuilder<W>,
        CTypeInfoBuilder<Z>,
    >: Build_15 + Build_14,
{
    #[inline(always)]
    unsafe fn make(
        func: Option<unsafe fn(usize, i32, T, U, V, W, X) -> Y>,
        int64_rep: Int64Representation,
    ) -> CFunction {
        CFunctionArgUnwrap::<Option<unsafe fn(usize, i32, T, U, V, W, X) -> Y>>::make_int64_representation_5::<Z>(
            func, int64_rep,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    Make<unsafe fn(usize, i32, T, U, V, W, X, *mut FastApiCallbackOptions) -> Y, (), (), ()>
    for CFunctionArgUnwrap<Option<unsafe fn(usize, i32, T, U, V, W, X, *mut FastApiCallbackOptions) -> Y>>
where
    CFunctionBuilder: Fn__3<T, U, V, W, X, Y>,
    CFunctionBuilderWithFunctionCTypeInfoBuilderObject<
        CTypeInfoBuilder<Y>,
        CTypeInfoBuilder<T>,
        CTypeInfoBuilder<U>,
        CTypeInfoBuilder<V>,
        CTypeInfoBuilder<W>,
        CTypeInfoBuilder<X>,
    >: Build_13 + Build_12,
{
    #[inline(always)]
    unsafe fn make(
        func: Option<unsafe fn(usize, i32, T, U, V, W, X, *mut FastApiCallbackOptions) -> Y>,
        int64_rep: Int64Representation,
    ) -> CFunction {
        CFunctionArgUnwrap::<Option<unsafe fn(usize, i32, T, U, V, W, X, *mut FastApiCallbackOptions) -> Y>>::make_int64_representation_6(func, int64_rep)
    }
}

#[cfg(feature = "shell")]
rt::forward!(CFunctionArgUnwrap_5 as Make<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64, (), (), ()>: make(func: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>, int64_rep: Int64Representation) -> CFunction = Self::make_fn);
#[cfg(feature = "shell")]
rt::forward!(CFunctionArgUnwrap<Option<unsafe fn(usize) -> i32>> as Make<unsafe fn(usize) -> i32, (), (), ()>: make(func: Option<unsafe fn(usize) -> i32>, int64_rep: Int64Representation) -> CFunction = Self::make_fn_2);
#[cfg(feature = "shell")]
rt::forward!(CFunctionArgUnwrap_6 as Make<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32, (), (), ()>: make(func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>, int64_rep: Int64Representation) -> CFunction = Self::make_fn_3);

pub const FAST_API_POINTER_TAG: u16 = 40 - 1;
