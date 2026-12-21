// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/type-cache.cc, src/compiler/type-cache.h

use crate::src::base::lazy_instance::LeakyObject;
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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self) {
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"TypeCache".p());
        self.m().int8 = self.create_range_i8();
        self.m().uint8 = self.create_range_u8();
        self.m().uint8_clamped = self.uint8;
        self.m().uint8_or_minus_zero_or_nan = Type::union_(self.uint8, Type::minus_zero_or_nan(), self.zone());
        self.m().int16 = self.create_range_i16();
        self.m().uint16 = self.create_range_u16();
        self.m().unsigned31 = Type::unsigned31();
        self.m().int32 = Type::signed32();
        self.m().uint32 = Type::unsigned32();
        self.m().double_representable_int64 =
            self.create_range_with_min(isize::MIN as f64, MAX_DOUBLE_REPRESENTABLE_INT64);
        self.m().double_representable_int64_or_minus_zero =
            Type::union_(self.double_representable_int64, Type::minus_zero(), self.zone());
        self.m().double_representable_uint64 =
            self.create_range_with_min(usize::MIN as f64, MAX_DOUBLE_REPRESENTABLE_UINT64);
        self.m().float16 = Type::number();
        self.m().float32 = Type::number();
        self.m().float64 = Type::number();
        self.m().bigint64 = Type::signed_bigint64();
        self.m().big_uint64 = Type::unsigned_bigint64();
        self.m().holey_smi = Type::union_(Type::signed_small(), Type::hole(), self.zone());
        self.m().singleton_zero = self.create_range_with_min(0.0, 0.0);
        self.m().singleton_one = self.create_range_with_min(1.0, 1.0);
        self.m().singleton_ten = self.create_range_with_min(10.0, 10.0);
        self.m().singleton_minus_one = self.create_range_with_min(-1.0, -1.0);
        self.m().zero_or_minus_zero = Type::union_(self.singleton_zero, Type::minus_zero(), self.zone());
        self.m().zero_or_undefined = Type::union_(self.singleton_zero, Type::undefined(), self.zone());
        self.m().ten_or_undefined = Type::union_(self.singleton_ten, Type::undefined(), self.zone());
        self.m().minus_one_or_zero = self.create_range_with_min(-1.0, 0.0);
        self.m().minus_one_or_zero_or_one = self.create_range_with_min(-1.0, 1.0);
        self.m().minus_one_to_one_or_minus_zero_or_nan = Type::union_(
            Type::union_(self.create_range_with_min(-1.0, 1.0), Type::minus_zero(), self.zone()),
            Type::nan(),
            self.zone(),
        );
        self.m().zero_or_one = self.create_range_with_min(0.0, 1.0);
        self.m().zero_or_one_or_nan = Type::union_(self.zero_or_one, Type::nan(), self.zone());
        self.m().zero_to_thirty_one = self.create_range_with_min(0.0, 31.0);
        self.m().zero_to_thirty_two = self.create_range_with_min(0.0, 32.0);
        self.m().zeroish = Type::union_(self.singleton_zero, Type::minus_zero_or_nan(), self.zone());
        self.m().integer = self.create_range_with_min(-f64::INFINITY, f64::INFINITY);
        self.m().integer_or_minus_zero = Type::union_(self.integer, Type::minus_zero(), self.zone());
        self.m().integer_or_minus_zero_or_nan = Type::union_(self.integer_or_minus_zero, Type::nan(), self.zone());
        self.m().positive_integer = self.create_range_with_min(0.0, f64::INFINITY);
        self.m().positive_integer_or_minus_zero = Type::union_(self.positive_integer, Type::minus_zero(), self.zone());
        self.m().positive_integer_or_nan = Type::union_(self.positive_integer, Type::nan(), self.zone());
        self.m().positive_integer_or_minus_zero_or_nan =
            Type::union_(self.positive_integer_or_minus_zero, Type::nan(), self.zone());
        self.m().safe_integer = self.create_range_with_min(-MAX_SAFE_INTEGER, MAX_SAFE_INTEGER);
        self.m().additive_safe_integer =
            self.create_range_with_min(MIN_ADDITIVE_SAFE_INTEGER as f64, MAX_ADDITIVE_SAFE_INTEGER as f64);
        self.m().additive_safe_integer_feedback = self.create_range_with_min(
            MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK as f64,
            MAX_ADDITIVE_SAFE_INTEGER_FEEDBACK as f64,
        );
        self.m().additive_safe_integer_or_minus_zero =
            Type::union_(self.additive_safe_integer, Type::minus_zero(), self.zone());
        self.m().safe_integer_or_minus_zero = Type::union_(self.safe_integer, Type::minus_zero(), self.zone());
        self.m().positive_safe_integer = self.create_range_with_min(0.0, MAX_SAFE_INTEGER);
        self.m().fixed_array_length_type = self.create_range_with_min(0.0, FixedArray::MAX_LENGTH as f64);
        self.m().context_length_type = self.create_range_with_min(0.0, FixedArray::MAX_LENGTH as f64);
        self.m().weak_fixed_array_length_type = self.create_range_with_min(0.0, FixedArray::MAX_LENGTH as f64);
        self.m().fixed_double_array_length_type = self.create_range_with_min(0.0, MAX_LENGTH as f64);
        self.m().js_array_length_type = Type::unsigned32();
        self.m().js_array_buffer_byte_length_type =
            self.create_range_with_min(0.0, JSArrayBuffer::MAX_BYTE_LENGTH as f64);
        self.m().js_array_buffer_view_byte_length_type = self.js_array_buffer_byte_length_type;
        self.m().js_array_buffer_view_byte_offset_type = self.js_array_buffer_byte_length_type;
        self.m().js_typed_array_length_type = self.create_range_with_min(0.0, JSTypedArray::MAX_BYTE_LENGTH as f64);
        self.m().string_length_type = self.create_range_with_min(0.0, String::MAX_LENGTH as f64);
        self.m().time_value_type =
            self.create_range_with_min(-DateCache::MAX_TIME_IN_MS as f64, DateCache::MAX_TIME_IN_MS as f64);
        self.m().js_date_day_type = Type::union_(self.create_range_with_min(1.0, 31.0), Type::nan(), self.zone());
        self.m().js_date_hour_type = Type::union_(self.create_range_with_min(0.0, 23.0), Type::nan(), self.zone());
        self.m().js_date_minute_type = Type::union_(self.create_range_with_min(0.0, 59.0), Type::nan(), self.zone());
        self.m().js_date_month_type = Type::union_(self.create_range_with_min(0.0, 11.0), Type::nan(), self.zone());
        self.m().js_date_second_type = self.js_date_minute_type;
        self.m().js_date_value_type = Type::union_(self.time_value_type, Type::nan(), self.zone());
        self.m().js_date_weekday_type = Type::union_(self.create_range_with_min(0.0, 6.0), Type::nan(), self.zone());
        self.m().js_date_year_type =
            Type::union_(self.create_range_with_min(-271821.0, 2.7576e05), Type::nan(), self.zone());
        self.m().js_date_fields = [
            self.js_date_year_type,
            self.js_date_month_type,
            self.js_date_day_type,
            self.js_date_weekday_type,
            self.js_date_hour_type,
            self.js_date_minute_type,
            self.js_date_second_type,
        ];
        self.m().arguments_length_type = self.create_range_with_min(0.0, FixedArray::MAX_LENGTH as f64);
        self.m().rest_length_type = self.create_range_with_min(0.0, FixedArray::MAX_LENGTH as f64);
        self.m().js_array_iterator_kind_type = self.create_range_with_min(0.0, 2.0);
    }

    #[inline]
    pub unsafe fn create_range_i16(&self) -> Type {
        let min: i16 = i16::MIN;
        let max: i16 = i16::MAX;
        // DCHECK_EQ(min, static_cast<T>(static_cast<double>(min)));
        // DCHECK_EQ(max, static_cast<T>(static_cast<double>(max)));
        self.create_range_with_min(min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn create_range_i8(&self) -> Type {
        let min: i8 = i8::MIN;
        let max: i8 = i8::MAX;
        // DCHECK_EQ(min, static_cast<T>(static_cast<double>(min)));
        // DCHECK_EQ(max, static_cast<T>(static_cast<double>(max)));
        self.create_range_with_min(min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn create_range_u8(&self) -> Type {
        let min: u8 = u8::MIN;
        let max: u8 = u8::MAX;
        // DCHECK_EQ(min, static_cast<T>(static_cast<double>(min)));
        // DCHECK_EQ(max, static_cast<T>(static_cast<double>(max)));
        self.create_range_with_min(min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn create_range_u16(&self) -> Type {
        let min: u16 = u16::MIN;
        let max: u16 = u16::MAX;
        // DCHECK_EQ(min, static_cast<T>(static_cast<double>(min)));
        // DCHECK_EQ(max, static_cast<T>(static_cast<double>(max)));
        self.create_range_with_min(min as f64, max as f64)
    }

    #[inline]
    pub unsafe fn create_range_with_min(&self, min: f64, max: f64) -> Type { Type::range_f64(min, max, self.zone()) }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone.p() }

    pub unsafe fn get() -> Ptr<Self> {
        if GET_OBJECT_GUARD.begin() {
            GET_OBJECT.p().construct_type_cache();
            GET_OBJECT_GUARD.end();
        }
        GET_OBJECT.p().get()
    }
}

pub static GET_OBJECT: rt::Global<LeakyObject<TypeCache>> = rt::Global::zeroed();

pub static GET_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();
