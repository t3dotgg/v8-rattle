// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-typed-array.h

use crate::include::v8_array_buffer::{ArrayBufferBase, ArrayBufferView};
use crate::include::v8_internal::MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX;
use crate::include::v8_value::Value;
use rt::{Place as _, Ptr, Text as _};

/// A base class for an instance of TypedArray series of constructors
/// (ES6 draft 15.13.6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArray {
    pub _empty: u8,
}
const _: () = assert!(TypedArray::MAX_BYTE_LENGTH <= MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX);

impl TypedArray {
    /// The largest supported typed array byte size. Each subclass defines a
    /// type-specific kMaxLength for the maximum length that can be passed to New.
    pub const MAX_BYTE_LENGTH: usize = ArrayBufferBase::MAX_BYTE_LENGTH;

    #[inline(always)]
    pub unsafe fn cast(value: Ptr<Value>) -> Ptr<Self> { value.cast() }
}

rt::derives!(TypedArray as ArrayBufferView);

/// An instance of Uint8Array constructor (ES6 draft 15.13.6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8Array {
    pub _empty: u8,
}

impl Uint8Array {
    /// The largest Uint8Array size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<u8>();
}

rt::derives!(Uint8Array as TypedArray);

/// An instance of Uint8ClampedArray constructor (ES6 draft 15.13.6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint8ClampedArray {
    pub _empty: u8,
}

impl Uint8ClampedArray {
    /// The largest Uint8ClampedArray size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<u8>();
}

rt::derives!(Uint8ClampedArray as TypedArray);

/// An instance of Int8Array constructor (ES6 draft 15.13.6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int8Array {
    pub _empty: u8,
}

impl Int8Array {
    /// The largest Int8Array size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<i8>();
}

rt::derives!(Int8Array as TypedArray);

/// An instance of Uint16Array constructor (ES6 draft 15.13.6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint16Array {
    pub _empty: u8,
}

impl Uint16Array {
    /// The largest Uint16Array size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<u16>();
}

rt::derives!(Uint16Array as TypedArray);

/// An instance of Int16Array constructor (ES6 draft 15.13.6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int16Array {
    pub _empty: u8,
}

impl Int16Array {
    /// The largest Int16Array size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<i16>();
}

rt::derives!(Int16Array as TypedArray);

/// An instance of Uint32Array constructor (ES6 draft 15.13.6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32Array {
    pub _empty: u8,
}

impl Uint32Array {
    /// The largest Uint32Array size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<u32>();
}

rt::derives!(Uint32Array as TypedArray);

/// An instance of Int32Array constructor (ES6 draft 15.13.6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32Array {
    pub _empty: u8,
}

impl Int32Array {
    /// The largest Int32Array size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<i32>();
}

rt::derives!(Int32Array as TypedArray);

/// An instance of Float16Array constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float16Array {
    pub _empty: u8,
}

impl Float16Array {
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<u16>();
}

/// An instance of Float32Array constructor (ES6 draft 15.13.6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32Array {
    pub _empty: u8,
}

impl Float32Array {
    /// The largest Float32Array size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<f32>();
}

rt::derives!(Float32Array as TypedArray);

/// An instance of Float64Array constructor (ES6 draft 15.13.6).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64Array {
    pub _empty: u8,
}

impl Float64Array {
    /// The largest Float64Array size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<f64>();
}

rt::derives!(Float64Array as TypedArray);

/// An instance of BigInt64Array constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt64Array {
    pub _empty: u8,
}

impl BigInt64Array {
    /// The largest BigInt64Array size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<isize>();
}

/// An instance of BigUint64Array constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigUint64Array {
    pub _empty: u8,
}

impl BigUint64Array {
    /// The largest BigUint64Array size that can be constructed using New.
    pub const MAX_LENGTH: usize = TypedArray::MAX_BYTE_LENGTH / size_of::<usize>();
}
