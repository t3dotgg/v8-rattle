// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/type-cache.cc, src/compiler/type-cache.h

use crate::src::base::lazy_instance::LeakyObject;
use crate::src::common::globals::{
    kMaxAdditiveSafeInteger, kMaxAdditiveSafeIntegerFeedback, kMaxSafeInteger, kMinAdditiveSafeInteger,
    kMinAdditiveSafeIntegerFeedback,
};
use crate::src::compiler::globals::{kMaxDoubleRepresentableInt64, kMaxDoubleRepresentableUint64};
use crate::src::compiler::turbofan_types::Type;
use crate::src::date::date::DateCache;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::kMaxLength;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_objects::JSDate;
use crate::src::objects::string::String_;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

pub static TypeCache_Get_object: rt::Global<LeakyObject<TypeCache, 696>> = rt::Global::zeroed();

pub static TypeCache_Get_object_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TypeCache {
    pub unsafe fn Get() -> *const Self {
        if TypeCache_Get_object_guard.begin() {
            LeakyObject::<Self, 696>::base_ctor_233_d9d56(TypeCache_Get_object.p());
            TypeCache_Get_object_guard.end();
        }
        LeakyObject::<Self, 696>::base_get_2f7ae(TypeCache_Get_object.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCache {
    /// This has to be first for the initialization magic to work.
    pub allocator: AccountingAllocator,
    pub zone_: Zone,
    pub kInt8: Type,
    pub kUint8: Type,
    pub kUint8Clamped: Type,
    pub kUint8OrMinusZeroOrNaN: Type,
    pub kInt16: Type,
    pub kUint16: Type,
    pub kUnsigned31: Type,
    pub kInt32: Type,
    pub kUint32: Type,
    pub kDoubleRepresentableInt64: Type,
    pub kDoubleRepresentableInt64OrMinusZero: Type,
    pub kDoubleRepresentableUint64: Type,
    pub kFloat16: Type,
    pub kFloat32: Type,
    pub kFloat64: Type,
    pub kBigInt64: Type,
    pub kBigUint64: Type,
    pub kHoleySmi: Type,
    pub kSingletonZero: Type,
    pub kSingletonOne: Type,
    pub kSingletonTen: Type,
    pub kSingletonMinusOne: Type,
    pub kZeroOrMinusZero: Type,
    pub kZeroOrUndefined: Type,
    pub kTenOrUndefined: Type,
    pub kMinusOneOrZero: Type,
    pub kMinusOneOrZeroOrOne: Type,
    pub kMinusOneToOneOrMinusZeroOrNaN: Type,
    pub kZeroOrOne: Type,
    pub kZeroOrOneOrNaN: Type,
    pub kZeroToThirtyOne: Type,
    pub kZeroToThirtyTwo: Type,
    pub kZeroish: Type,
    pub kInteger: Type,
    pub kIntegerOrMinusZero: Type,
    pub kIntegerOrMinusZeroOrNaN: Type,
    pub kPositiveInteger: Type,
    pub kPositiveIntegerOrMinusZero: Type,
    pub kPositiveIntegerOrNaN: Type,
    pub kPositiveIntegerOrMinusZeroOrNaN: Type,
    pub kSafeInteger: Type,
    pub kAdditiveSafeInteger: Type,
    pub kAdditiveSafeIntegerFeedback: Type,
    pub kAdditiveSafeIntegerOrMinusZero: Type,
    pub kSafeIntegerOrMinusZero: Type,
    pub kPositiveSafeInteger: Type,
    /// The FixedArray::length property always contains a uint32 in the range
    /// [0, FixedArray::kMaxLength].
    pub kFixedArrayLengthType: Type,
    /// The Context::length property always contains a smi in the range
    /// [0, FixedArray::kMaxLength].
    pub kContextLengthType: Type,
    /// The WeakFixedArray::length property always contains a uint32
    pub kWeakFixedArrayLengthType: Type,
    /// The FixedDoubleArray::length property always contains a uint32 in the
    /// range [0, FixedDoubleArray::kMaxLength].
    pub kFixedDoubleArrayLengthType: Type,
    /// The JSArray::length property always contains a tagged number in the range
    /// [0, kMaxUInt32].
    pub kJSArrayLengthType: Type,
    /// The JSArrayBuffer::byte_length property is limited to safe integer range
    /// per specification, but on 32-bit architectures is implemented as uint32_t
    /// field, so it's in the [0, kMaxUInt32] range in that case.
    pub kJSArrayBufferByteLengthType: Type,
    /// The type for the JSArrayBufferView::byte_length property is the same as
    /// JSArrayBuffer::byte_length above.
    pub kJSArrayBufferViewByteLengthType: Type,
    /// The type for the JSArrayBufferView::byte_offset property is the same as
    /// JSArrayBuffer::byte_length above.
    pub kJSArrayBufferViewByteOffsetType: Type,
    /// The JSTypedArray::length property always contains an untagged number in
    /// the range [0, JSTypedArray::kMaxByteLength].
    pub kJSTypedArrayLengthType: Type,
    /// The String::length property always contains a smi in the range
    /// [0, String::kMaxLength].
    pub kStringLengthType: Type,
    /// A time value always contains a tagged number in the range
    /// [-kMaxTimeInMs, kMaxTimeInMs].
    pub kTimeValueType: Type,
    /// The JSDate::day property always contains a tagged number in the range
    /// [1, 31] or NaN.
    pub kJSDateDayType: Type,
    /// The JSDate::hour property always contains a tagged number in the range
    /// [0, 23] or NaN.
    pub kJSDateHourType: Type,
    /// The JSDate::minute property always contains a tagged number in the range
    /// [0, 59] or NaN.
    pub kJSDateMinuteType: Type,
    /// The JSDate::month property always contains a tagged number in the range
    /// [0, 11] or NaN.
    pub kJSDateMonthType: Type,
    /// The JSDate::second property always contains a tagged number in the range
    /// [0, 59] or NaN.
    pub kJSDateSecondType: Type,
    /// The JSDate::value property always contains a tagged number in the range
    /// [-kMaxTimeInMs, kMaxTimeInMs] or NaN.
    pub kJSDateValueType: Type,
    /// The JSDate::weekday property always contains a tagged number in the range
    /// [0, 6] or NaN.
    pub kJSDateWeekdayType: Type,
    /// The JSDate::year property always contains a tagged number in the range
    /// [-271821, 275760] or NaN.
    pub kJSDateYearType: Type,
    pub kJSDateFields: [Type; JSDate::kFirstUncachedField as usize],
    /// The valid number of arguments for JavaScript functions. We can never
    /// materialize more than the max size of a fixed array, because we require a
    /// fixed array in spread/apply calls.
    pub kArgumentsLengthType: Type,
    /// The valid number of arguments for rest parameters. We can never
    /// materialize more than the max size of a fixed array, because we require a
    /// fixed array in spread/apply calls.
    pub kRestLengthType: Type,
    /// The JSArrayIterator::kind property always contains an integer in the
    /// range [0, 2], representing the possible IterationKinds.
    pub kJSArrayIteratorKindType: Type,
}
const _: () = assert!(JSDate::kYear as i32 == 0);
const _: () = assert!(JSDate::kMonth as i32 == 1);
const _: () = assert!(JSDate::kDay as i32 == 2);
const _: () = assert!(JSDate::kWeekday as i32 == 3);
const _: () = assert!(JSDate::kHour as i32 == 4);
const _: () = assert!(JSDate::kMinute as i32 == 5);
const _: () = assert!(JSDate::kSecond as i32 == 6);
const _: () = assert!(JSDate::kFirstUncachedField as i32 == 7);

impl TypeCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccountingAllocator::ctor(&raw mut (*this).allocator);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator, c"TypeCache".as_ptr());
        (*this).kInt8 = Self::CreateRange_i8(this);
        (*this).kUint8 = Self::CreateRange_u8(this);
        (*this).kUint8Clamped = (*this).kUint8;
        (*this).kUint8OrMinusZeroOrNaN = Type::Union((*this).kUint8, Type::MinusZeroOrNaN(), Self::zone(this));
        (*this).kInt16 = Self::CreateRange_i16(this);
        (*this).kUint16 = Self::CreateRange_u16(this);
        (*this).kUnsigned31 = Type::Unsigned31();
        (*this).kInt32 = Type::Signed32();
        (*this).kUint32 = Type::Unsigned32();
        (*this).kDoubleRepresentableInt64 = Self::CreateRange(this, isize::MIN as f64, kMaxDoubleRepresentableInt64);
        (*this).kDoubleRepresentableInt64OrMinusZero =
            Type::Union((*this).kDoubleRepresentableInt64, Type::MinusZero(), Self::zone(this));
        (*this).kDoubleRepresentableUint64 = Self::CreateRange(this, usize::MIN as f64, kMaxDoubleRepresentableUint64);
        (*this).kFloat16 = Type::Number();
        (*this).kFloat32 = Type::Number();
        (*this).kFloat64 = Type::Number();
        (*this).kBigInt64 = Type::SignedBigInt64();
        (*this).kBigUint64 = Type::UnsignedBigInt64();
        (*this).kHoleySmi = Type::Union(Type::SignedSmall(), Type::Hole(), Self::zone(this));
        (*this).kSingletonZero = Self::CreateRange(this, 0.0, 0.0);
        (*this).kSingletonOne = Self::CreateRange(this, 1.0, 1.0);
        (*this).kSingletonTen = Self::CreateRange(this, 10.0, 10.0);
        (*this).kSingletonMinusOne = Self::CreateRange(this, -1.0, -1.0);
        (*this).kZeroOrMinusZero = Type::Union((*this).kSingletonZero, Type::MinusZero(), Self::zone(this));
        (*this).kZeroOrUndefined = Type::Union((*this).kSingletonZero, Type::Undefined(), Self::zone(this));
        (*this).kTenOrUndefined = Type::Union((*this).kSingletonTen, Type::Undefined(), Self::zone(this));
        (*this).kMinusOneOrZero = Self::CreateRange(this, -1.0, 0.0);
        (*this).kMinusOneOrZeroOrOne = Self::CreateRange(this, -1.0, 1.0);
        (*this).kMinusOneToOneOrMinusZeroOrNaN = Type::Union(
            Type::Union(Self::CreateRange(this, -1.0, 1.0), Type::MinusZero(), Self::zone(this)),
            Type::NaN(),
            Self::zone(this),
        );
        (*this).kZeroOrOne = Self::CreateRange(this, 0.0, 1.0);
        (*this).kZeroOrOneOrNaN = Type::Union((*this).kZeroOrOne, Type::NaN(), Self::zone(this));
        (*this).kZeroToThirtyOne = Self::CreateRange(this, 0.0, 31.0);
        (*this).kZeroToThirtyTwo = Self::CreateRange(this, 0.0, 32.0);
        (*this).kZeroish = Type::Union((*this).kSingletonZero, Type::MinusZeroOrNaN(), Self::zone(this));
        (*this).kInteger = Self::CreateRange(this, -f64::INFINITY, f64::INFINITY);
        (*this).kIntegerOrMinusZero = Type::Union((*this).kInteger, Type::MinusZero(), Self::zone(this));
        (*this).kIntegerOrMinusZeroOrNaN = Type::Union((*this).kIntegerOrMinusZero, Type::NaN(), Self::zone(this));
        (*this).kPositiveInteger = Self::CreateRange(this, 0.0, f64::INFINITY);
        (*this).kPositiveIntegerOrMinusZero =
            Type::Union((*this).kPositiveInteger, Type::MinusZero(), Self::zone(this));
        (*this).kPositiveIntegerOrNaN = Type::Union((*this).kPositiveInteger, Type::NaN(), Self::zone(this));
        (*this).kPositiveIntegerOrMinusZeroOrNaN =
            Type::Union((*this).kPositiveIntegerOrMinusZero, Type::NaN(), Self::zone(this));
        (*this).kSafeInteger = Self::CreateRange(this, -kMaxSafeInteger, kMaxSafeInteger);
        (*this).kAdditiveSafeInteger =
            Self::CreateRange(this, kMinAdditiveSafeInteger as f64, kMaxAdditiveSafeInteger as f64);
        (*this).kAdditiveSafeIntegerFeedback =
            Self::CreateRange(this, kMinAdditiveSafeIntegerFeedback as f64, kMaxAdditiveSafeIntegerFeedback as f64);
        (*this).kAdditiveSafeIntegerOrMinusZero =
            Type::Union((*this).kAdditiveSafeInteger, Type::MinusZero(), Self::zone(this));
        (*this).kSafeIntegerOrMinusZero = Type::Union((*this).kSafeInteger, Type::MinusZero(), Self::zone(this));
        (*this).kPositiveSafeInteger = Self::CreateRange(this, 0.0, kMaxSafeInteger);
        (*this).kFixedArrayLengthType = Self::CreateRange(this, 0.0, FixedArray::kMaxLength as f64);
        (*this).kContextLengthType = Self::CreateRange(this, 0.0, FixedArray::kMaxLength as f64);
        (*this).kWeakFixedArrayLengthType = Self::CreateRange(this, 0.0, FixedArray::kMaxLength as f64);
        (*this).kFixedDoubleArrayLengthType = Self::CreateRange(this, 0.0, kMaxLength as f64);
        (*this).kJSArrayLengthType = Type::Unsigned32();
        (*this).kJSArrayBufferByteLengthType = Self::CreateRange(this, 0.0, JSArrayBuffer::kMaxByteLength as f64);
        (*this).kJSArrayBufferViewByteLengthType = (*this).kJSArrayBufferByteLengthType;
        (*this).kJSArrayBufferViewByteOffsetType = (*this).kJSArrayBufferByteLengthType;
        (*this).kJSTypedArrayLengthType = Self::CreateRange(this, 0.0, JSTypedArray::kMaxByteLength as f64);
        (*this).kStringLengthType = Self::CreateRange(this, 0.0, String_::kMaxLength as f64);
        (*this).kTimeValueType =
            Self::CreateRange(this, -DateCache::kMaxTimeInMs as f64, DateCache::kMaxTimeInMs as f64);
        (*this).kJSDateDayType = Type::Union(Self::CreateRange(this, 1.0, 31.0), Type::NaN(), Self::zone(this));
        (*this).kJSDateHourType = Type::Union(Self::CreateRange(this, 0.0, 23.0), Type::NaN(), Self::zone(this));
        (*this).kJSDateMinuteType = Type::Union(Self::CreateRange(this, 0.0, 59.0), Type::NaN(), Self::zone(this));
        (*this).kJSDateMonthType = Type::Union(Self::CreateRange(this, 0.0, 11.0), Type::NaN(), Self::zone(this));
        (*this).kJSDateSecondType = (*this).kJSDateMinuteType;
        (*this).kJSDateValueType = Type::Union((*this).kTimeValueType, Type::NaN(), Self::zone(this));
        (*this).kJSDateWeekdayType = Type::Union(Self::CreateRange(this, 0.0, 6.0), Type::NaN(), Self::zone(this));
        (*this).kJSDateYearType =
            Type::Union(Self::CreateRange(this, -271821.0, 2.7576e05), Type::NaN(), Self::zone(this));
        (*this).kJSDateFields = [
            (*this).kJSDateYearType,
            (*this).kJSDateMonthType,
            (*this).kJSDateDayType,
            (*this).kJSDateWeekdayType,
            (*this).kJSDateHourType,
            (*this).kJSDateMinuteType,
            (*this).kJSDateSecondType,
        ];
        (*this).kArgumentsLengthType = Self::CreateRange(this, 0.0, FixedArray::kMaxLength as f64);
        (*this).kRestLengthType = Self::CreateRange(this, 0.0, FixedArray::kMaxLength as f64);
        (*this).kJSArrayIteratorKindType = Self::CreateRange(this, 0.0, 2.0);
    }

    #[inline]
    pub unsafe fn CreateRange_i16(this: *mut Self) -> Type {
        let min: i16 = i16::MIN;
        let max: i16 = i16::MAX;
        Self::CreateRange(this, min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn CreateRange_i8(this: *mut Self) -> Type {
        let min: i8 = i8::MIN;
        let max: i8 = i8::MAX;
        Self::CreateRange(this, min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn CreateRange_u8(this: *mut Self) -> Type {
        let min: u8 = u8::MIN;
        let max: u8 = u8::MAX;
        Self::CreateRange(this, min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn CreateRange_u16(this: *mut Self) -> Type {
        let min: u16 = u16::MIN;
        let max: u16 = u16::MAX;
        Self::CreateRange(this, min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn CreateRange(this: *mut Self, min: f64, max: f64) -> Type {
        Type::Range_f64(min, max, Self::zone(this))
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }
}
