// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/type-cache.cc, src/compiler/type-cache.h

use crate::src::base::lazy_instance::{Construct, LeakyObject};
use crate::src::common::globals::{
    MAX_ADDITIVE_SAFE_INTEGER, MAX_ADDITIVE_SAFE_INTEGER_FEEDBACK, MAX_SAFE_INTEGER, MIN_ADDITIVE_SAFE_INTEGER,
    MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK,
};
use crate::src::compiler::globals::{MAX_DOUBLE_REPRESENTABLE_INT64, MAX_DOUBLE_REPRESENTABLE_UINT64};
use crate::src::compiler::turbofan_types::Type;
use crate::src::date::date::DateCache;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::MAX_LENGTH;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_objects::JSDateFieldIndex;
use crate::src::objects::string::String;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCache {
    /// This has to be first for the initialization magic to work.
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub int8: Type,
    pub uint8: Type,
    pub uint8_clamped: Type,
    pub uint8_or_minus_zero_or_nan: Type,
    pub int16: Type,
    pub uint16: Type,
    pub unsigned31: Type,
    pub int32: Type,
    pub uint32: Type,
    pub double_representable_int64: Type,
    pub double_representable_int64_or_minus_zero: Type,
    pub double_representable_uint64: Type,
    pub float16: Type,
    pub float32: Type,
    pub float64: Type,
    pub bigint64: Type,
    pub big_uint64: Type,
    pub holey_smi: Type,
    pub singleton_zero: Type,
    pub singleton_one: Type,
    pub singleton_ten: Type,
    pub singleton_minus_one: Type,
    pub zero_or_minus_zero: Type,
    pub zero_or_undefined: Type,
    pub ten_or_undefined: Type,
    pub minus_one_or_zero: Type,
    pub minus_one_or_zero_or_one: Type,
    pub minus_one_to_one_or_minus_zero_or_nan: Type,
    pub zero_or_one: Type,
    pub zero_or_one_or_nan: Type,
    pub zero_to_thirty_one: Type,
    pub zero_to_thirty_two: Type,
    pub zeroish: Type,
    pub integer: Type,
    pub integer_or_minus_zero: Type,
    pub integer_or_minus_zero_or_nan: Type,
    pub positive_integer: Type,
    pub positive_integer_or_minus_zero: Type,
    pub positive_integer_or_nan: Type,
    pub positive_integer_or_minus_zero_or_nan: Type,
    pub safe_integer: Type,
    pub additive_safe_integer: Type,
    pub additive_safe_integer_feedback: Type,
    pub additive_safe_integer_or_minus_zero: Type,
    pub safe_integer_or_minus_zero: Type,
    pub positive_safe_integer: Type,
    /// The FixedArray::length property always contains a uint32 in the range
    /// [0, FixedArray::MAX_LENGTH].
    pub fixed_array_length_type: Type,
    /// The Context::length property always contains a smi in the range
    /// [0, FixedArray::MAX_LENGTH].
    pub context_length_type: Type,
    /// The WeakFixedArray::length property always contains a uint32
    pub weak_fixed_array_length_type: Type,
    /// The FixedDoubleArray::length property always contains a uint32 in the
    /// range [0, FixedDoubleArray::kMaxLength].
    pub fixed_double_array_length_type: Type,
    /// The JSArray::length property always contains a tagged number in the range
    /// [0, kMaxUInt32].
    pub js_array_length_type: Type,
    /// The JSArrayBuffer::byte_length property is limited to safe integer range
    /// per specification, but on 32-bit architectures is implemented as uint32_t
    /// field, so it's in the [0, kMaxUInt32] range in that case.
    pub js_array_buffer_byte_length_type: Type,
    /// The type for the JSArrayBufferView::byte_length property is the same as
    /// JSArrayBuffer::byte_length above.
    pub js_array_buffer_view_byte_length_type: Type,
    /// The type for the JSArrayBufferView::byte_offset property is the same as
    /// JSArrayBuffer::byte_length above.
    pub js_array_buffer_view_byte_offset_type: Type,
    /// The JSTypedArray::length property always contains an untagged number in
    /// the range [0, JSTypedArray::MAX_BYTE_LENGTH].
    pub js_typed_array_length_type: Type,
    /// The String::length property always contains a smi in the range
    /// [0, String::MAX_LENGTH].
    pub string_length_type: Type,
    /// A time value always contains a tagged number in the range
    /// [-kMaxTimeInMs, MAX_TIME_IN_MS].
    pub time_value_type: Type,
    /// The JSDate::day property always contains a tagged number in the range
    /// [1, 31] or NaN.
    pub js_date_day_type: Type,
    /// The JSDate::hour property always contains a tagged number in the range
    /// [0, 23] or NaN.
    pub js_date_hour_type: Type,
    /// The JSDate::minute property always contains a tagged number in the range
    /// [0, 59] or NaN.
    pub js_date_minute_type: Type,
    /// The JSDate::month property always contains a tagged number in the range
    /// [0, 11] or NaN.
    pub js_date_month_type: Type,
    /// The JSDate::second property always contains a tagged number in the range
    /// [0, 59] or NaN.
    pub js_date_second_type: Type,
    /// The JSDate::value property always contains a tagged number in the range
    /// [-kMaxTimeInMs, MAX_TIME_IN_MS] or NaN.
    pub js_date_value_type: Type,
    /// The JSDate::weekday property always contains a tagged number in the range
    /// [0, 6] or NaN.
    pub js_date_weekday_type: Type,
    /// The JSDate::year property always contains a tagged number in the range
    /// [-271821, 275760] or NaN.
    pub js_date_year_type: Type,
    pub js_date_fields: [Type; JSDateFieldIndex::FIRST_UNCACHED_FIELD as usize],
    /// The valid number of arguments for JavaScript functions. We can never
    /// materialize more than the max size of a fixed array, because we require a
    /// fixed array in spread/apply calls.
    pub arguments_length_type: Type,
    /// The valid number of arguments for rest parameters. We can never
    /// materialize more than the max size of a fixed array, because we require a
    /// fixed array in spread/apply calls.
    pub rest_length_type: Type,
    /// The JSArrayIterator::kind property always contains an integer in the
    /// range [0, 2], representing the possible IterationKinds.
    pub js_array_iterator_kind_type: Type,
}
const _: () = assert!(JSDateFieldIndex::Year as i32 == 0);
const _: () = assert!(JSDateFieldIndex::Month as i32 == 1);
const _: () = assert!(JSDateFieldIndex::Day as i32 == 2);
const _: () = assert!(JSDateFieldIndex::Weekday as i32 == 3);
const _: () = assert!(JSDateFieldIndex::Hour as i32 == 4);
const _: () = assert!(JSDateFieldIndex::Minute as i32 == 5);
const _: () = assert!(JSDateFieldIndex::Second as i32 == 6);
const _: () = assert!(JSDateFieldIndex::FIRST_UNCACHED_FIELD as i32 == 7);

impl TypeCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"TypeCache".as_ptr());
        (*this).int8 = Self::create_range_i8(this);
        (*this).uint8 = Self::create_range_u8(this);
        (*this).uint8_clamped = (*this).uint8;
        (*this).uint8_or_minus_zero_or_nan = Type::union_((*this).uint8, Type::minus_zero_or_nan(), Self::zone(this));
        (*this).int16 = Self::create_range_i16(this);
        (*this).uint16 = Self::create_range_u16(this);
        (*this).unsigned31 = Type::unsigned31();
        (*this).int32 = Type::signed32();
        (*this).uint32 = Type::unsigned32();
        (*this).double_representable_int64 =
            Self::create_range_with_min(this, isize::MIN as f64, MAX_DOUBLE_REPRESENTABLE_INT64);
        (*this).double_representable_int64_or_minus_zero =
            Type::union_((*this).double_representable_int64, Type::minus_zero(), Self::zone(this));
        (*this).double_representable_uint64 =
            Self::create_range_with_min(this, usize::MIN as f64, MAX_DOUBLE_REPRESENTABLE_UINT64);
        (*this).float16 = Type::number();
        (*this).float32 = Type::number();
        (*this).float64 = Type::number();
        (*this).bigint64 = Type::signed_bigint64();
        (*this).big_uint64 = Type::unsigned_bigint64();
        (*this).holey_smi = Type::union_(Type::signed_small(), Type::hole(), Self::zone(this));
        (*this).singleton_zero = Self::create_range_with_min(this, 0.0, 0.0);
        (*this).singleton_one = Self::create_range_with_min(this, 1.0, 1.0);
        (*this).singleton_ten = Self::create_range_with_min(this, 10.0, 10.0);
        (*this).singleton_minus_one = Self::create_range_with_min(this, -1.0, -1.0);
        (*this).zero_or_minus_zero = Type::union_((*this).singleton_zero, Type::minus_zero(), Self::zone(this));
        (*this).zero_or_undefined = Type::union_((*this).singleton_zero, Type::undefined(), Self::zone(this));
        (*this).ten_or_undefined = Type::union_((*this).singleton_ten, Type::undefined(), Self::zone(this));
        (*this).minus_one_or_zero = Self::create_range_with_min(this, -1.0, 0.0);
        (*this).minus_one_or_zero_or_one = Self::create_range_with_min(this, -1.0, 1.0);
        (*this).minus_one_to_one_or_minus_zero_or_nan = Type::union_(
            Type::union_(Self::create_range_with_min(this, -1.0, 1.0), Type::minus_zero(), Self::zone(this)),
            Type::nan(),
            Self::zone(this),
        );
        (*this).zero_or_one = Self::create_range_with_min(this, 0.0, 1.0);
        (*this).zero_or_one_or_nan = Type::union_((*this).zero_or_one, Type::nan(), Self::zone(this));
        (*this).zero_to_thirty_one = Self::create_range_with_min(this, 0.0, 31.0);
        (*this).zero_to_thirty_two = Self::create_range_with_min(this, 0.0, 32.0);
        (*this).zeroish = Type::union_((*this).singleton_zero, Type::minus_zero_or_nan(), Self::zone(this));
        (*this).integer = Self::create_range_with_min(this, -f64::INFINITY, f64::INFINITY);
        (*this).integer_or_minus_zero = Type::union_((*this).integer, Type::minus_zero(), Self::zone(this));
        (*this).integer_or_minus_zero_or_nan =
            Type::union_((*this).integer_or_minus_zero, Type::nan(), Self::zone(this));
        (*this).positive_integer = Self::create_range_with_min(this, 0.0, f64::INFINITY);
        (*this).positive_integer_or_minus_zero =
            Type::union_((*this).positive_integer, Type::minus_zero(), Self::zone(this));
        (*this).positive_integer_or_nan = Type::union_((*this).positive_integer, Type::nan(), Self::zone(this));
        (*this).positive_integer_or_minus_zero_or_nan =
            Type::union_((*this).positive_integer_or_minus_zero, Type::nan(), Self::zone(this));
        (*this).safe_integer = Self::create_range_with_min(this, -MAX_SAFE_INTEGER, MAX_SAFE_INTEGER);
        (*this).additive_safe_integer =
            Self::create_range_with_min(this, MIN_ADDITIVE_SAFE_INTEGER as f64, MAX_ADDITIVE_SAFE_INTEGER as f64);
        (*this).additive_safe_integer_feedback = Self::create_range_with_min(
            this,
            MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK as f64,
            MAX_ADDITIVE_SAFE_INTEGER_FEEDBACK as f64,
        );
        (*this).additive_safe_integer_or_minus_zero =
            Type::union_((*this).additive_safe_integer, Type::minus_zero(), Self::zone(this));
        (*this).safe_integer_or_minus_zero = Type::union_((*this).safe_integer, Type::minus_zero(), Self::zone(this));
        (*this).positive_safe_integer = Self::create_range_with_min(this, 0.0, MAX_SAFE_INTEGER);
        (*this).fixed_array_length_type = Self::create_range_with_min(this, 0.0, FixedArray::MAX_LENGTH as f64);
        (*this).context_length_type = Self::create_range_with_min(this, 0.0, FixedArray::MAX_LENGTH as f64);
        (*this).weak_fixed_array_length_type = Self::create_range_with_min(this, 0.0, FixedArray::MAX_LENGTH as f64);
        (*this).fixed_double_array_length_type = Self::create_range_with_min(this, 0.0, MAX_LENGTH as f64);
        (*this).js_array_length_type = Type::unsigned32();
        (*this).js_array_buffer_byte_length_type =
            Self::create_range_with_min(this, 0.0, JSArrayBuffer::MAX_BYTE_LENGTH as f64);
        (*this).js_array_buffer_view_byte_length_type = (*this).js_array_buffer_byte_length_type;
        (*this).js_array_buffer_view_byte_offset_type = (*this).js_array_buffer_byte_length_type;
        (*this).js_typed_array_length_type =
            Self::create_range_with_min(this, 0.0, JSTypedArray::MAX_BYTE_LENGTH as f64);
        (*this).string_length_type = Self::create_range_with_min(this, 0.0, String::MAX_LENGTH as f64);
        (*this).time_value_type =
            Self::create_range_with_min(this, -DateCache::MAX_TIME_IN_MS as f64, DateCache::MAX_TIME_IN_MS as f64);
        (*this).js_date_day_type =
            Type::union_(Self::create_range_with_min(this, 1.0, 31.0), Type::nan(), Self::zone(this));
        (*this).js_date_hour_type =
            Type::union_(Self::create_range_with_min(this, 0.0, 23.0), Type::nan(), Self::zone(this));
        (*this).js_date_minute_type =
            Type::union_(Self::create_range_with_min(this, 0.0, 59.0), Type::nan(), Self::zone(this));
        (*this).js_date_month_type =
            Type::union_(Self::create_range_with_min(this, 0.0, 11.0), Type::nan(), Self::zone(this));
        (*this).js_date_second_type = (*this).js_date_minute_type;
        (*this).js_date_value_type = Type::union_((*this).time_value_type, Type::nan(), Self::zone(this));
        (*this).js_date_weekday_type =
            Type::union_(Self::create_range_with_min(this, 0.0, 6.0), Type::nan(), Self::zone(this));
        (*this).js_date_year_type =
            Type::union_(Self::create_range_with_min(this, -271821.0, 2.7576e05), Type::nan(), Self::zone(this));
        (*this).js_date_fields = [
            (*this).js_date_year_type,
            (*this).js_date_month_type,
            (*this).js_date_day_type,
            (*this).js_date_weekday_type,
            (*this).js_date_hour_type,
            (*this).js_date_minute_type,
            (*this).js_date_second_type,
        ];
        (*this).arguments_length_type = Self::create_range_with_min(this, 0.0, FixedArray::MAX_LENGTH as f64);
        (*this).rest_length_type = Self::create_range_with_min(this, 0.0, FixedArray::MAX_LENGTH as f64);
        (*this).js_array_iterator_kind_type = Self::create_range_with_min(this, 0.0, 2.0);
    }

    #[inline]
    pub unsafe fn create_range_i16(this: *mut Self) -> Type {
        let min: i16 = i16::MIN;
        let max: i16 = i16::MAX;
        // DCHECK_EQ(min, static_cast<T>(static_cast<double>(min)));
        // DCHECK_EQ(max, static_cast<T>(static_cast<double>(max)));
        Self::create_range_with_min(this, min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn create_range_i8(this: *mut Self) -> Type {
        let min: i8 = i8::MIN;
        let max: i8 = i8::MAX;
        // DCHECK_EQ(min, static_cast<T>(static_cast<double>(min)));
        // DCHECK_EQ(max, static_cast<T>(static_cast<double>(max)));
        Self::create_range_with_min(this, min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn create_range_u8(this: *mut Self) -> Type {
        let min: u8 = u8::MIN;
        let max: u8 = u8::MAX;
        // DCHECK_EQ(min, static_cast<T>(static_cast<double>(min)));
        // DCHECK_EQ(max, static_cast<T>(static_cast<double>(max)));
        Self::create_range_with_min(this, min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn create_range_u16(this: *mut Self) -> Type {
        let min: u16 = u16::MIN;
        let max: u16 = u16::MAX;
        // DCHECK_EQ(min, static_cast<T>(static_cast<double>(min)));
        // DCHECK_EQ(max, static_cast<T>(static_cast<double>(max)));
        Self::create_range_with_min(this, min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn create_range_with_min(this: *mut Self, min: f64, max: f64) -> Type {
        Type::range_f64(min, max, Self::zone(this))
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone }
}

rt::forward!(TypeCache as Construct: construct(this: *mut Self) = Self::construct);

impl TypeCache {
    pub unsafe fn get() -> *const Self {
        if GET_OBJECT_GUARD.begin() {
            LeakyObject::<Self>::construct_2(GET_OBJECT.p());
            GET_OBJECT_GUARD.end();
        }
        LeakyObject::<Self>::get_type_cache(GET_OBJECT.p())
    }
}

pub static GET_OBJECT: rt::Global<LeakyObject<TypeCache>> = rt::Global::zeroed();

pub static GET_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();
