// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright (c) 2014 the Dart project authors.  Please see the AUTHORS file [1]
// for details. All rights reserved. Use of this source code is governed by a
// BSD-style license that can be found in the LICENSE file [2].
//
// [1] https://github.com/dart-lang/sdk/blob/master/AUTHORS
// [2] https://github.com/dart-lang/sdk/blob/master/LICENSE
//
// Copyright 2009 The Go Authors. All rights reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file [3].
//
// [3] https://golang.org/LICENSE
//
// From src/objects/bigint.cc, src/objects/bigint.h

use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, nothing};
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::utility::pair;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_1, BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_8, BitField,
};
use crate::src::base::hashing::{hash32, hash64};
use crate::src::base::logging::{fatal_no_security_impact, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::Double;
use crate::src::base::strong_alias::ClearRecordedSlots;
use crate::src::base::vector::Vector;
use crate::src::bigint::bigint;
use crate::src::bigint::bigint::{
    Digits, FromStringAccumulator, Processor, RWDigits, RightShiftState, Status, add_digits_, add_one, add_signed,
    add_signed_result_length, as_int_n, as_int_n_result_length, as_uint_n_neg, as_uint_n_neg_result_length,
    as_uint_n_pos, as_uint_n_pos_result_length, bitwise_and_neg_neg, bitwise_and_pos_neg, bitwise_and_pos_pos,
    bitwise_or_neg_neg, bitwise_or_pos_neg, bitwise_or_pos_pos, bitwise_xor_neg_neg, bitwise_xor_pos_neg,
    bitwise_xor_pos_pos, compare, divide_result_length, divide_small, left_shift, modulo_result_length, modulo_small,
    multiply_result_length, multiply_small, right_shift, subtract_digits_, subtract_one, subtract_signed,
    subtract_signed_result_length,
};
use crate::src::bigint::tostring::to_string_result_length;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, AllocationType, BITS_PER_BYTE, MAX_INT, MAX_UINT32, MIN_INT, RELEASE_STORE,
    ReleaseStoreTag, SYSTEM_POINTER_SIZE, ShouldThrow, ToPrimitiveHint,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::bits::count_leading_zeros_usize;
use crate::src::copies::lib::math::abs;
use crate::src::execution::isolate::{
    Isolate, assign_return_on_exception_6, throw_new_error, throw_new_error_2, throw_new_error_4,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::numbers::conversions::{Allocate, double_to_integer, string_to_bigint};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_bigint, is_js_receiver, is_string};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{ComparisonResult, Object};
use crate::src::objects::oddball::is_boolean;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::UnalignedValueMember;
use crate::src::objects::union::Number;
use crate::src::sandbox::check::sbxcheck;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_heap_number, src::objects::object_predicates::is_number};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBase {
    pub base: PrimitiveHeapObject,
    pub bitfield: atomic<u32, __atomic_base<u32>>,
    pub flexible_array_member_data: [UnalignedValueMember<usize, 8>; 0],
}

rt::derives!(BigIntBase, base: PrimitiveHeapObject);
// kMaxLength definition assumes this:
const _: () = assert!(BigIntBase::DIGIT_SIZE == SYSTEM_POINTER_SIZE as u32);

impl BigIntBase {
    #[inline]
    pub unsafe fn length(&self) -> u32 {
        BitField::<u32, 8, 24, u32>::decode::<{ BIT_FIELD_MASK_8 }, { BIT_FIELD_SHIFT_8 }>(
            self.bitfield.load(MEMORY_ORDER_RELAXED),
        )
    }

    /// For use by the GC.
    #[inline]
    pub unsafe fn length_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> u32 {
        BitField::<u32, 8, 24, u32>::decode::<{ BIT_FIELD_MASK_8 }, { BIT_FIELD_SHIFT_8 }>(
            self.bitfield.load(MEMORY_ORDER_ACQUIRE),
        )
    }

    /// Maximum BigInt length, somewhat arbitrarily chosen.
    pub const MAX_BITS_BITS: u32 = 30;

    pub const MAX_LENGTH: u32 = (((1 << Self::MAX_BITS_BITS) - 1) / (SYSTEM_POINTER_SIZE * BITS_PER_BYTE)) as u32;

    /// ~1 billion.
    pub const MAX_BITS: u32 = Self::MAX_LENGTH * SYSTEM_POINTER_SIZE as u32 * BITS_PER_BYTE as u32;

    pub const DIGIT_SIZE: u32 = size_of::<usize>() as u32;

    pub const DIGIT_BITS: u32 = Self::DIGIT_SIZE * BITS_PER_BYTE as u32;

    /// sign() == true means negative.
    #[inline]
    pub unsafe fn sign(&self) -> bool {
        <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(
            self.bitfield.load(MEMORY_ORDER_RELAXED),
        )
    }

    #[inline]
    pub unsafe fn digit(&self, n: u32) -> usize {
        self.raw_digits().cast::<UnalignedValueMember<usize, 8>>().offset(n as isize).value()
    }

    #[inline]
    pub unsafe fn is_zero(&self) -> bool { self.length() == 0 }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(BigInt, base.flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn raw_digits_mut(&self) -> Ptr<[UnalignedValueMember<usize, 8>; 0]> {
        self.flexible_array_member_data.p()
    }

    #[inline]
    pub unsafe fn raw_digits(&self) -> Ptr<[UnalignedValueMember<usize, 8>; 0]> { self.flexible_array_member_data.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreshlyAllocatedBigInt {
    pub base: BigIntBase,
}

rt::derives!(FreshlyAllocatedBigInt, base: BigIntBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt {
    pub base: BigIntBase,
}

rt::derives!(BigInt, base: BigIntBase);

impl BigInt {
    #[inline]
    pub unsafe fn to_boolean(&self) -> bool { !self.is_zero() }

    #[inline]
    pub unsafe fn hash(&self) -> u32 {
        hash32(self.length() | if self.sign() { 1i32 << 30 } else { 0i32 } as u32)
            ^ hash64(if self.is_zero() { 0 } else { self.digit(0) }) as u32
    }

    #[inline]
    pub unsafe fn is_negative(&self) -> bool { self.sign() }

    #[inline]
    pub unsafe fn size_for(length: u32) -> u32 {
        (size_of::<Self>() as u32).wrapping_add(length.wrapping_mul(BigIntBase::DIGIT_SIZE))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutableBigInt {
    pub base: FreshlyAllocatedBigInt,
}

rt::derives!(MutableBigInt, base: FreshlyAllocatedBigInt);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MutableBigIntRounding {
    RoundDown,
    Tie,
    RoundUp,
}

impl MutableBigInt {
    #[inline]
    pub unsafe fn zero<IsolateT: Copy>(isolate: Ptr<IsolateT>, allocation: AllocationType) -> Handle_2<BigInt>
    where
        Self: Make<IsolateT>,
    {
        // TODO(jkummerow): Consider caching a canonical zero-BigInt.
        Self::make_immutable_handle(<Self as Make<IsolateT>>::make(isolate, 0, allocation).to_handle_checked())
    }

    pub unsafe fn make_immutable_handle(result: Handle_2<Self>) -> Handle_2<BigInt> {
        Self::canonicalize(result.deref());
        cast::<BigInt, Self, _, _>(result)
    }

    #[inline]
    pub unsafe fn digit_ismax(x: usize) -> bool { !x == 0 }

    #[inline]
    pub unsafe fn set_sign(&self, new_sign: bool) {
        self.bitfield.store(
            <BitField<bool, 0, 1>>::update::<{ <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }>(
                self.bitfield.load(MEMORY_ORDER_RELAXED),
                new_sign,
            ),
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn set_length(&self, new_length: u32, p2: ReleaseStoreTag) {
        self.bitfield.store(
            BitField::<u32, 8, 24, u32>::update::<
                { BIT_FIELD_MASK_8 },
                { BitField::<u32, 8, 24, u32>::MAX },
                { BIT_FIELD_SHIFT_8 },
            >(self.bitfield.load(MEMORY_ORDER_RELAXED), new_length),
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn initialize_bitfield(&self, sign: bool, length: u32) {
        self.bitfield.store(
            BitField::<u32, 8, 24, u32>::encode::<{ BitField::<u32, 8, 24, u32>::MAX }, { BIT_FIELD_SHIFT_8 }>(length)
                | <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(sign),
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn set_digit(&self, n: u32, value: usize) {
        self.raw_digits_mut().cast::<UnalignedValueMember<usize, 8>>().offset(n as isize).set_value(value);
    }
}

pub trait Make<IsolateT>: Sized {
    unsafe fn make(isolate: Ptr<IsolateT>, length: u32, allocation: AllocationType) -> MaybeHandle<MutableBigInt>;
}

impl BigIntBase {
    pub unsafe fn digits(&self) -> Digits { Digits::with_mem(self.raw_digits().cast(), self.length()) }
}

impl MutableBigInt {
    pub unsafe fn rw_digits(&self) -> RWDigits { RWDigits::new(self.raw_digits_mut().cast(), self.length()) }
}

pub unsafe fn throw_bigint_too_big<T: Copy>(isolate: Ptr<Isolate>) -> MaybeHandle<T> {
    // If the result of a BigInt computation is truncated to 64 bit, Turbofan
    // can sometimes truncate intermediate results already, which can prevent
    // those from exceeding the maximum length, effectively preventing a
    // range_error from being thrown. As this is a performance optimization, this
    // behavior is accepted. To prevent the correctness fuzzer from detecting this
    // difference, we crash the program.
    if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
        fatal_no_security_impact(c"Aborting on invalid BigInt length".p(), rt::va!());
    }
    throw_new_error_2!(isolate, new_range_error(MessageTemplate::BigIntTooBig));
}

pub unsafe fn throw_bigint_too_big_mutable_bigint(isolate: Ptr<LocalIsolate>) -> MaybeHandle<MutableBigInt> {
    // If the result of a BigInt computation is truncated to 64 bit, Turbofan
    // can sometimes truncate intermediate results already, which can prevent
    // those from exceeding the maximum length, effectively preventing a
    // range_error from being thrown. As this is a performance optimization, this
    // behavior is accepted. To prevent the correctness fuzzer from detecting this
    // difference, we crash the program.
    if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
        fatal_no_security_impact(c"Aborting on invalid BigInt length".p(), rt::va!());
    }
    isolate.throw(isolate.factory().new_range_error(MessageTemplate::BigIntTooBig).deref_object());
    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
}

impl MutableBigInt {
    /// Allocation helpers.
    pub unsafe fn make_isolate(isolate: Ptr<Isolate>, length: u32, allocation: AllocationType) -> MaybeHandle<Self> {
        if length > BigIntBase::MAX_LENGTH {
            return throw_bigint_too_big(isolate);
        }
        let result = cast::<Self, FreshlyAllocatedBigInt, _, Handle_2<Self>>(
            isolate.factory().new_bigint::<Isolate>(length, allocation),
        );
        result.initialize_bitfield(false, length);
        MaybeHandle::from_handle(result)
    }

    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<Self> {
        if length > BigIntBase::MAX_LENGTH {
            return throw_bigint_too_big_mutable_bigint(isolate);
        }
        let result = cast::<Self, FreshlyAllocatedBigInt, _, Handle_2<Self>>(
            isolate.factory().new_bigint::<LocalIsolate>(length, allocation),
        );
        result.initialize_bitfield(false, length);
        MaybeHandle::from_handle(result)
    }
}

rt::forward!(MutableBigInt as Make<Isolate>: make(isolate: Ptr<Isolate>, length: u32, allocation: AllocationType) -> MaybeHandle<MutableBigInt> = Self::make_isolate);
rt::forward!(MutableBigInt as Make<LocalIsolate>: make(isolate: Ptr<LocalIsolate>, length: u32, allocation: AllocationType) -> MaybeHandle<MutableBigInt> = Self::make_local_isolate);

impl MutableBigInt {
    pub unsafe fn new_from_int(isolate: Ptr<Isolate>, value: i32) -> Handle_2<BigInt> {
        if value == 0 {
            return Self::zero(isolate, AllocationType::Young);
        }
        let result = cast::<Self, FreshlyAllocatedBigInt, _, Handle_2<Self>>(
            isolate.factory().new_bigint::<Isolate>(1, AllocationType::Young),
        );
        let sign = value < 0;
        result.initialize_bitfield(sign, 1);
        if !sign {
            result.set_digit(0, value as usize);
        } else if value == MIN_INT {
            const { assert!(MIN_INT == i32::MIN) };
            result.set_digit(0, MAX_INT as usize + 1);
        } else {
            result.set_digit(0, -value as usize);
        }
        Self::make_immutable_handle(result)
    }

    pub unsafe fn new_from_double(isolate: Ptr<Isolate>, value: f64) -> Handle_2<BigInt> {
        rt::dcheck!(value == rt::math::floor(value));
        if value == 0.0 {
            return Self::zero(isolate, AllocationType::Young);
        }
        let sign = value < 0.0; // -0 was already handled above.
        let double_bits = bit_cast::<usize, _>(value.p());
        let raw_exponent = (double_bits >> Double::PHYSICAL_SIGNIFICAND_SIZE) as i32 & 0x7FF;
        rt::dcheck!(raw_exponent != 0x7FF);
        rt::dcheck!(raw_exponent >= 0x3FF);
        let exponent = (raw_exponent - 0x3FF) as u32;
        let digits = exponent / BigIntBase::DIGIT_BITS + 1;
        let result = cast::<Self, FreshlyAllocatedBigInt, _, Handle_2<Self>>(
            isolate.factory().new_bigint::<Isolate>(digits, AllocationType::Young),
        );
        result.initialize_bitfield(sign, digits);
        // We construct a BigInt from the double {value} by shifting its mantissa
        // according to its exponent and mapping the bit pattern onto digits.
        //
        //               <----------- bitlength = exponent + 1 ----------->
        //                <----- 52 ------> <------ trailing zeroes ------>
        // mantissa:     1yyyyyyyyyyyyyyyyy 0000000000000000000000000000000
        // digits:    0001xxxx xxxxxxxx xxxxxxxx xxxxxxxx xxxxxxxx xxxxxxxx
        //                <-->          <------>
        //          msd_topbit         DIGIT_BITS
        //
        let mut mantissa = (double_bits & Double::SIGNIFICAND_MASK) | Double::HIDDEN_BIT;
        let mantissa_top_bit = (Double::SIGNIFICAND_SIZE - 1) as u32; // 0-indexed.
        // 0-indexed position of most significant bit in the most significant digit.
        let msd_topbit = exponent % BigIntBase::DIGIT_BITS;
        // Number of unused bits in {mantissa}. We'll keep them shifted to the
        // left (i.e. most significant part) of the underlying uint64_t.
        let mut remaining_mantissa_bits: u32 = 0;
        // Next digit under construction.
        // First, build the MSD by shifting the mantissa appropriately.
        let mut digit: usize;
        if msd_topbit < mantissa_top_bit {
            remaining_mantissa_bits = mantissa_top_bit - msd_topbit;
            digit = mantissa.wrapping_shr(remaining_mantissa_bits);
            mantissa = mantissa.wrapping_shl(64u32.wrapping_sub(remaining_mantissa_bits));
        } else {
            rt::dcheck!(msd_topbit >= mantissa_top_bit);
            digit = mantissa << (msd_topbit - mantissa_top_bit);
            mantissa = 0;
        }
        result.set_digit(digits - 1, digit);
        // Then fill in the rest of the digits.
        const { assert!(BigIntBase::MAX_LENGTH < MAX_INT as u32) };
        let mut digit_index = digits.wrapping_sub(2) as i32;
        while digit_index >= 0 {
            if remaining_mantissa_bits > 0 {
                remaining_mantissa_bits = remaining_mantissa_bits.wrapping_sub(BigIntBase::DIGIT_BITS);
                if size_of::<usize>() == 4 {
                    digit = mantissa >> 32;
                    mantissa = mantissa << 32;
                } else {
                    rt::dcheck!(size_of::<usize>() == 8);
                    digit = mantissa;
                    mantissa = 0;
                }
            } else {
                digit = 0;
            }
            result.set_digit(digit_index as u32, digit);
            digit_index -= 1;
        }
        Self::make_immutable_handle(result)
    }

    pub unsafe fn copy(isolate: Ptr<Isolate>, source: DirectHandle<BigIntBase>) -> Handle_2<Self> {
        let length = source.length();
        // Allocating a BigInt of the same length as an existing BigInt cannot throw.
        let result = Self::make_isolate(isolate, length, AllocationType::Young).to_handle_checked();
        rt::memcpy(
            result.raw_digits_mut().cast::<rt::c_void>(),
            source.raw_digits_mut().cast::<rt::c_void>(),
            length.wrapping_mul(BigIntBase::DIGIT_SIZE) as usize,
        );
        result
    }

    pub unsafe fn initialize_digits(&self, length: u32, value: u8) {
        rt::memset(
            self.raw_digits_mut().cast::<rt::c_void>(),
            value as i32,
            length.wrapping_mul(BigIntBase::DIGIT_SIZE) as usize,
        );
    }

    /// Bottleneck for converting MutableBigInts to BigInts.
    pub unsafe fn make_immutable(maybe: MaybeHandle<Self>) -> MaybeHandle<BigInt> {
        let mut result = Handle_2::<Self>::new();
        if !maybe.to_handle(result.p()) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle(Self::make_immutable_handle(result))
    }

    pub unsafe fn make_immutable_handle_with_length(
        result: Handle_2<Self>,
        length: u32,
        top_digit: usize,
    ) -> Handle_2<BigInt> {
        rt::dcheck!(length == BigIntBase::length(&result));
        rt::dcheck!(!(length > 0) || top_digit == BigIntBase::digit(&result, length - 1));
        if top_digit == 0 {
            Self::canonicalize_slow(result.deref(), length);
        }
        cast::<BigInt, Self, _, _>(result)
    }

    #[inline(never)]
    pub unsafe fn canonicalize_slow(result: Tagged<Self>, old_length: u32) {
        let mut new_length = old_length;
        if new_length > 0 {
            rt::dcheck!(0 == BigIntBase::digit(&result, new_length.wrapping_sub(1)));
            new_length = new_length.wrapping_sub(1);
            while new_length > 0 && result.digit(new_length - 1) == 0 {
                new_length -= 1;
            }
        }
        let to_trim = old_length.wrapping_sub(new_length);
        if to_trim != 0 {
            let heap = Isolate::Current().heap_mut();
            if !HeapLayout::in_any_large_space(result.base) {
                let old_size = BigInt::size_for(old_length);
                let new_size = BigInt::size_for(new_length);
                heap.notify_object_size_change(
                    result.base,
                    old_size as i32,
                    new_size as i32,
                    ClearRecordedSlots::new(false),
                );
            }
            result.set_length(new_length, RELEASE_STORE);
            // Canonicalize -0n.
            if new_length == 0 {
                result.set_sign(false);
                // TODO(jkummerow): If we cache a canonical 0n, return that here.
            }
        }
        rt::dcheck!(
            !(BigIntBase::length(&result) > 0)
                || BigIntBase::digit(&result, BigIntBase::length(&result).wrapping_sub(1)) != 0
        ); // MSD is non-zero.
        // Callers that don't require trimming must ensure this themselves.
        rt::dcheck!(!(BigIntBase::length(&result) == 0) || BigIntBase::sign(&result) == false);
    }

    #[inline(always)]
    pub unsafe fn canonicalize(result: Tagged<Self>) {
        // Check if we need to right-trim any leading zero-digits.
        let old_length = result.length();
        if old_length > 0 && result.digit(old_length - 1) != 0 {
            return;
        }
        Self::canonicalize_slow(result, old_length);
    }

    #[inline(always)]
    pub unsafe fn canonicalize_with_length(result: Tagged<Self>, length: u32, top_digit: usize) {
        rt::dcheck!(length == BigIntBase::length(&result));
        rt::dcheck!(!(length > 0) || BigIntBase::digit(&result, length - 1) == top_digit);
        if top_digit != 0 {
            return;
        }
        Self::canonicalize_slow(result, length);
    }
}

impl BigInt {
    /// Special functions for StringToBigIntHelper:
    pub unsafe fn zero<IsolateT: Copy>(isolate: Ptr<IsolateT>, allocation: AllocationType) -> Handle_2<Self>
    where
        MutableBigInt: Make<IsolateT>,
    {
        MutableBigInt::zero::<IsolateT>(isolate, allocation)
    }

    /// Implementation of the Spec methods, see:
    /// https://tc39.es/proposal-bigint/#sec-numeric-types
    /// Sections 1.1.1 through 1.1.19.
    pub unsafe fn unary_minus(isolate: Ptr<Isolate>, x: DirectHandle<Self>) -> Handle_2<Self> {
        // Special case: There is no -0n.
        if x.is_zero() {
            return indirect_handle_with_isolate(x, isolate);
        }
        let result = MutableBigInt::copy(isolate, DirectHandle::from_direct_handle_bigint(x));
        result.set_sign(!x.sign());
        MutableBigInt::make_immutable_handle(result)
    }

    pub unsafe fn bitwise_not(isolate: Ptr<Isolate>, x: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        let result: MaybeHandle<MutableBigInt> = if x.sign() {
            // ~(-x) == ~(~(x-1)) == x-1
            MaybeHandle::<MutableBigInt>::from_handle(MutableBigInt::absolute_sub_one(
                isolate,
                DirectHandle::from_direct_handle_bigint(x),
            ))
        } else {
            // ~x == -x-1 == -(x+1)
            MutableBigInt::absolute_add_one(isolate, DirectHandle::from_direct_handle_bigint(x), true, Tagged::new())
        };
        MaybeDirectHandle::from_maybe_handle(MutableBigInt::make_immutable(result))
    }

    pub unsafe fn exponentiate(
        isolate: Ptr<Isolate>,
        base: DirectHandle<Self>,
        exponent: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If exponent is < 0, throw a RangeError exception.
        if exponent.sign() {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::MustBePositive,
                    isolate
                        .factory()
                        .new_string_from_static_chars::<9>(Ptr::new(rt::literal(b"Exponent\0")), AllocationType::Young)
                )
            );
        }
        // 2. If base is 0n and exponent is 0n, return 1n.
        if exponent.is_zero() {
            return MaybeDirectHandle::from_handle::<Self, _>(MutableBigInt::new_from_int(isolate, 1));
        }
        // 3. Return a BigInt representing the mathematical value of base raised
        //    to the power exponent.
        if base.is_zero() {
            return MaybeDirectHandle::from_direct_handle(base);
        }
        if base.length() == 1 && base.digit(0) == 1 {
            // (-1) ** even_number == 1.
            if base.sign() && (exponent.digit(0) & 1) == 0 {
                return MaybeDirectHandle::from_handle::<Self, _>(Self::unary_minus(isolate, base));
            }
            // (-1) ** odd_number == -1; 1 ** anything == 1.
            return MaybeDirectHandle::from_direct_handle(base);
        }
        // For all bases >= 2, very large exponents would lead to unrepresentable
        // results.
        const { assert!((BigIntBase::MAX_BITS as usize) < usize::MAX) };
        if exponent.length() > 1 {
            return MaybeDirectHandle::from_maybe_handle(throw_bigint_too_big::<Self>(isolate));
        }
        let exp_value = exponent.digit(0);
        if exp_value == 1 {
            return MaybeDirectHandle::from_direct_handle(base);
        }
        if exp_value >= BigIntBase::MAX_BITS as usize {
            return MaybeDirectHandle::from_maybe_handle(throw_bigint_too_big::<Self>(isolate));
        }
        const { assert!(BigIntBase::MAX_BITS <= MAX_UINT32) };
        let mut n = exp_value as u32;
        if base.length() == 1 && base.digit(0) == 2 {
            // Fast path for 2^n.
            let needed_digits: u32 = 1 + n / BigIntBase::DIGIT_BITS;
            let mut result = Handle_2::<MutableBigInt>::new();
            if !MutableBigInt::make_isolate(isolate, needed_digits, AllocationType::Young).to_handle(result.p()) {
                return MaybeDirectHandle::new();
            }
            result.initialize_digits(needed_digits, 0);
            // All bits are zero. Now set the n-th bit.
            let msd: usize = 1 << (n % BigIntBase::DIGIT_BITS);
            result.set_digit(needed_digits - 1, msd);
            // Result is negative for odd powers of -2n.
            if base.sign() {
                result.set_sign((n & 1) != 0);
            }
            return MaybeDirectHandle::from_handle::<Self, _>(MutableBigInt::make_immutable_handle(result));
        }
        let mut result = <DirectHandle<Self>>::new();
        let mut running_square = base;
        // This implicitly sets the result's sign correctly.
        if (n & 1) != 0 {
            result = base;
        }
        n >>= 1;
        while n != 0 {
            let mut maybe_result =
                MaybeDirectHandle::from_maybe_handle(Self::multiply(isolate, running_square, running_square));
            if !maybe_result.to_handle(running_square.p()) {
                return maybe_result;
            }
            if (n & 1) != 0 {
                if result.is_null() {
                    result = running_square;
                } else {
                    maybe_result =
                        MaybeDirectHandle::from_maybe_handle(Self::multiply(isolate, result, running_square));
                    if !maybe_result.to_handle(result.p()) {
                        return maybe_result;
                    }
                }
            }
            n >>= 1;
        }
        MaybeDirectHandle::from_direct_handle(result)
    }

    pub unsafe fn multiply(isolate: Ptr<Isolate>, x: DirectHandle<Self>, y: DirectHandle<Self>) -> MaybeHandle<Self> {
        if x.is_zero() {
            return MaybeHandle::from_handle(indirect_handle_with_isolate(x, isolate));
        }
        if y.is_zero() {
            return MaybeHandle::from_handle(indirect_handle_with_isolate(y, isolate));
        }
        let result_length = multiply_result_length(x.digits(), y.digits());
        let mut result = Handle_2::<MutableBigInt>::new();
        if !MutableBigInt::make_isolate(isolate, result_length, AllocationType::Young).to_handle(result.p()) {
            return MaybeHandle::new();
        }
        let mut x_2 = x.digits();
        let mut y_2 = y.digits();
        let mut z = result.rw_digits();
        let result_sign = x.sign() != y.sign();
        let pair { first: success, second: top_digit } = multiply_small(z.p(), x_2.p(), y_2.p());
        if success {
            result.set_sign(result_sign);
            return MaybeHandle::from_handle(MutableBigInt::make_immutable_handle_with_length(
                result,
                z.len(),
                top_digit,
            ));
        }
        let status = isolate.bigint_processor().multiply_large(z.p(), x_2.p(), y_2.p());
        if matches!(status, Status::Interrupted) {
            isolate.terminate_execution();
            return MaybeHandle::new();
        }
        result.set_sign(result_sign);
        MaybeHandle::from_handle(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn divide(isolate: Ptr<Isolate>, x: DirectHandle<Self>, y: DirectHandle<Self>) -> MaybeHandle<Self> {
        // 1. If y is 0n, throw a RangeError exception.
        if y.is_zero() {
            throw_new_error_2!(isolate, new_range_error(MessageTemplate::BigIntDivZero));
        }
        // 2. Let quotient be the mathematical value of x divided by y.
        // 3. Return a BigInt representing quotient rounded towards 0 to the next
        //    integral value.
        if compare(x.digits(), y.digits()) < 0 {
            return MaybeHandle::from_handle(Self::zero(isolate, AllocationType::Young));
        }
        let result_sign = x.sign() != y.sign();
        if y.length() == 1 && y.digit(0) == 1 {
            return MaybeHandle::from_handle::<Self>(if result_sign == x.sign() {
                indirect_handle_with_isolate(x, isolate)
            } else {
                Self::unary_minus(isolate, x)
            });
        }
        let mut quotient = Handle_2::<MutableBigInt>::new();
        let result_length = divide_result_length(x.digits(), y.digits());
        if !MutableBigInt::make_isolate(isolate, result_length, AllocationType::Young).to_handle(quotient.p()) {
            return MaybeHandle::new();
        }
        let mut x_2 = x.digits();
        let mut y_2 = y.digits();
        let mut z = quotient.rw_digits();
        let pair { first: success, second: top_digit } = divide_small(z.p(), x_2, y_2.p());
        if success {
            quotient.set_sign(result_sign);
            return MaybeHandle::from_handle(MutableBigInt::make_immutable_handle_with_length(
                quotient,
                z.len(),
                top_digit,
            ));
        }
        let status = isolate.bigint_processor().divide_large(z.p(), x_2.p(), y_2.p());
        if matches!(status, Status::Interrupted) {
            isolate.terminate_execution();
            return MaybeHandle::new();
        }
        quotient.set_sign(result_sign);
        MaybeHandle::from_handle(MutableBigInt::make_immutable_handle(quotient))
    }

    pub unsafe fn remainder(isolate: Ptr<Isolate>, x: DirectHandle<Self>, y: DirectHandle<Self>) -> MaybeHandle<Self> {
        // 1. If y is 0n, throw a RangeError exception.
        if y.is_zero() {
            throw_new_error_2!(isolate, new_range_error(MessageTemplate::BigIntDivZero));
        }
        // 2. Return the BigInt representing x modulo y.
        // See https://github.com/tc39/proposal-bigint/issues/84 though.
        if compare(x.digits(), y.digits()) < 0 {
            return MaybeHandle::from_handle(indirect_handle_with_isolate(x, isolate));
        }
        if y.length() == 1 && y.digit(0) == 1 {
            return MaybeHandle::from_handle(Self::zero(isolate, AllocationType::Young));
        }
        let mut remainder = Handle_2::<MutableBigInt>::new();
        let result_length = modulo_result_length(y.digits());
        if !MutableBigInt::make_isolate(isolate, result_length, AllocationType::Young).to_handle(remainder.p()) {
            return MaybeHandle::new();
        }
        let mut x_2 = x.digits();
        let mut y_2 = y.digits();
        let mut z = remainder.rw_digits();
        let pair { first: success, second: top_digit } = modulo_small(z.p(), x_2.p(), y_2.p());
        if success {
            remainder.set_sign(x.sign());
            return MaybeHandle::from_handle(MutableBigInt::make_immutable_handle_with_length(
                remainder,
                z.len(),
                top_digit,
            ));
        }
        let status = isolate.bigint_processor().modulo_large(z.p(), x_2.p(), y_2.p());
        if matches!(status, Status::Interrupted) {
            isolate.terminate_execution();
            return MaybeHandle::new();
        }
        remainder.set_sign(x.sign());
        MaybeHandle::from_handle(MutableBigInt::make_immutable_handle(remainder))
    }

    pub unsafe fn add(isolate: Ptr<Isolate>, x: DirectHandle<Self>, y: DirectHandle<Self>) -> MaybeHandle<Self> {
        if x.is_zero() {
            return MaybeHandle::from_handle(indirect_handle_with_isolate(y, isolate));
        }
        if y.is_zero() {
            return MaybeHandle::from_handle(indirect_handle_with_isolate(x, isolate));
        }
        let xsign = x.sign();
        let ysign = y.sign();
        let result_length = add_signed_result_length(x.length(), y.length(), xsign == ysign);
        let mut result = Handle_2::<MutableBigInt>::new();
        if !MutableBigInt::make_isolate(isolate, result_length, AllocationType::Young).to_handle(result.p()) {
            // Allocation fails when {result_length} exceeds the max BigInt size.
            return MaybeHandle::new();
        }
        let result_sign = add_signed(result.rw_digits(), x.digits(), xsign, y.digits(), ysign);
        result.set_sign(result_sign);
        MaybeHandle::from_handle(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn subtract(isolate: Ptr<Isolate>, x: DirectHandle<Self>, y: DirectHandle<Self>) -> MaybeHandle<Self> {
        if y.is_zero() {
            return MaybeHandle::from_handle(indirect_handle_with_isolate(x, isolate));
        }
        if x.is_zero() {
            return MaybeHandle::from_handle(Self::unary_minus(isolate, y));
        }
        let xsign = x.sign();
        let ysign = y.sign();
        let result_length = subtract_signed_result_length(x.length(), y.length(), xsign == ysign);
        let mut result = Handle_2::<MutableBigInt>::new();
        if !MutableBigInt::make_isolate(isolate, result_length, AllocationType::Young).to_handle(result.p()) {
            // Allocation fails when {result_length} exceeds the max BigInt size.
            return MaybeHandle::new();
        }
        let result_sign = subtract_signed(result.rw_digits(), x.digits(), xsign, y.digits(), ysign);
        result.set_sign(result_sign);
        MaybeHandle::from_handle(MutableBigInt::make_immutable_handle(result))
    }
}

/// Produces comparison result for {left_negative} == sign(x) != sign(y).
pub unsafe fn unequal_sign(left_negative: bool) -> ComparisonResult {
    if left_negative { ComparisonResult::LessThan } else { ComparisonResult::GreaterThan }
}

/// Produces result for |x| > |y|, with {both_negative} == sign(x) == sign(y);
pub unsafe fn absolute_greater(both_negative: bool) -> ComparisonResult {
    if both_negative { ComparisonResult::LessThan } else { ComparisonResult::GreaterThan }
}

/// Produces result for |x| < |y|, with {both_negative} == sign(x) == sign(y).
pub unsafe fn absolute_less(both_negative: bool) -> ComparisonResult {
    if both_negative { ComparisonResult::GreaterThan } else { ComparisonResult::LessThan }
}

impl BigInt {
    /// More convenient version of "bool LessThan(x, y)".
    /// (Never returns kUndefined.)
    pub unsafe fn compare_to_bigint(x: DirectHandle<Self>, y: DirectHandle<Self>) -> ComparisonResult {
        let x_sign = x.sign();
        if x_sign != y.sign() {
            return unequal_sign(x_sign);
        }
        let result = compare(x.digits(), y.digits());
        if result > 0 {
            return absolute_greater(x_sign);
        }
        if result < 0 {
            return absolute_less(x_sign);
        }
        ComparisonResult::Equal
    }

    pub unsafe fn equal_to_bigint(x: Tagged<Self>, y: Tagged<Self>) -> bool {
        if x.sign() != y.sign() {
            return false;
        }
        if x.length() != y.length() {
            return false;
        }
        let mut i: u32 = 0;
        while i < x.length() {
            if x.digit(i) != y.digit(i) {
                return false;
            }
            i += 1;
        }
        true
    }

    /// Other parts of the public interface.
    pub unsafe fn increment(isolate: Ptr<Isolate>, x: DirectHandle<Self>) -> MaybeHandle<Self> {
        if x.sign() {
            let result = MutableBigInt::absolute_sub_one(isolate, DirectHandle::from_direct_handle_bigint(x));
            result.set_sign(true);
            MaybeHandle::<Self>::from_handle(MutableBigInt::make_immutable_handle(result))
        } else {
            MutableBigInt::make_immutable(MutableBigInt::absolute_add_one(
                isolate,
                DirectHandle::from_direct_handle_bigint(x),
                false,
                Tagged::new(),
            ))
        }
    }

    pub unsafe fn decrement(isolate: Ptr<Isolate>, x: DirectHandle<Self>) -> MaybeHandle<Self> {
        let result: MaybeHandle<MutableBigInt> = if x.sign() {
            MutableBigInt::absolute_add_one(isolate, DirectHandle::from_direct_handle_bigint(x), true, Tagged::new())
        } else if x.is_zero() {
            // TODO(jkummerow): Consider caching a canonical -1n BigInt.
            return MaybeHandle::from_handle(MutableBigInt::new_from_int(isolate, -1));
        } else {
            MaybeHandle::<MutableBigInt>::from_handle(MutableBigInt::absolute_sub_one(
                isolate,
                DirectHandle::from_direct_handle_bigint(x),
            ))
        };
        MutableBigInt::make_immutable(result)
    }

    pub unsafe fn compare_to_string(
        isolate: Ptr<Isolate>,
        x: DirectHandle<Self>,
        y: DirectHandle<String>,
    ) -> Maybe<ComparisonResult> {
        // a. Let ny be StringToBigInt(y);
        let maybe_ny = MaybeDirectHandle::from_maybe_handle(string_to_bigint(isolate, y));
        // b. If ny is NaN, return undefined.
        let mut ny = <DirectHandle<Self>>::new();
        if !maybe_ny.to_handle(ny.p()) {
            if isolate.has_exception() {
                return nothing::<ComparisonResult>();
            } else {
                return just(ComparisonResult::Undefined);
            }
        }
        // c. Return BigInt::lessThan(x, ny).
        just(Self::compare_to_bigint(x, ny))
    }

    pub unsafe fn equal_to_string(
        isolate: Ptr<Isolate>,
        x: DirectHandle<Self>,
        y: DirectHandle<String>,
    ) -> Maybe<bool> {
        // a. Let n be StringToBigInt(y).
        let maybe_n = MaybeDirectHandle::from_maybe_handle(string_to_bigint(isolate, y));
        // b. If n is NaN, return false.
        let mut n = <DirectHandle<Self>>::new();
        if !maybe_n.to_handle(n.p()) {
            if isolate.has_exception() {
                return nothing::<bool>();
            } else {
                return just(false);
            }
        }
        // c. Return the result of x == n.
        just(Self::equal_to_bigint(x.deref(), n.deref()))
    }

    pub unsafe fn equal_to_number(x: DirectHandle<Self>, y: DirectHandle<Object, Handle<Object>>) -> bool {
        rt::dcheck!(is_number(y.deref_object()));
        // a. If x or y are any of NaN, +∞, or -∞, return false.
        // b. If the mathematical value of x is equal to the mathematical value of y,
        //    return true, otherwise return false.
        if HeapObject::is_smi_object(y.deref_object()) {
            let value = Smi::to_int(y.deref_object());
            if value == 0 {
                return x.is_zero();
            }
            // Any multi-digit BigInt is bigger than a Smi.
            return x.length() == 1 && x.sign() == (value < 0) && x.digit(0) == abs(value as isize) as usize;
        }
        rt::dcheck!(is_heap_number(y.deref_object()));
        let value = cast::<HeapNumber, Object, _, DirectHandle<HeapNumber>>(y).value();
        matches!(Self::compare_to_double(x, value), ComparisonResult::Equal)
    }

    pub unsafe fn compare_to_number(
        x: DirectHandle<Self>,
        y: DirectHandle<Object, Handle<Object>>,
    ) -> ComparisonResult {
        rt::dcheck!(is_number(y.deref_object()));
        if HeapObject::is_smi_object(y.deref_object()) {
            let x_sign = x.sign();
            let y_value = Smi::to_int(y.deref_object());
            let y_sign = y_value < 0;
            if x_sign != y_sign {
                return unequal_sign(x_sign);
            }
            if x.is_zero() {
                rt::dcheck!(!y_sign);
                return if y_value == 0 { ComparisonResult::Equal } else { ComparisonResult::LessThan };
            }
            // Any multi-digit BigInt is bigger than a Smi.
            if x.length() > 1 {
                return absolute_greater(x_sign);
            }
            let abs_value = abs(y_value as isize) as usize;
            let x_digit = x.digit(0);
            if x_digit > abs_value {
                return absolute_greater(x_sign);
            }
            if x_digit < abs_value {
                return absolute_less(x_sign);
            }
            return ComparisonResult::Equal;
        }
        rt::dcheck!(is_heap_number(y.deref_object()));
        let value = cast::<HeapNumber, Object, _, DirectHandle<HeapNumber>>(y).value();
        Self::compare_to_double(x, value)
    }

    pub unsafe fn compare_to_double(x: DirectHandle<Self>, y: f64) -> ComparisonResult {
        if isnan_f64(y) {
            return ComparisonResult::Undefined;
        }
        if y == f64::INFINITY {
            return ComparisonResult::LessThan;
        }
        if y == -f64::INFINITY {
            return ComparisonResult::GreaterThan;
        }
        let x_sign = x.sign();
        // Note that this is different from the double's sign bit for -0. That's
        // intentional because -0 must be treated like 0.
        let y_sign = y < 0.0;
        if x_sign != y_sign {
            return unequal_sign(x_sign);
        }
        if y == 0.0 {
            rt::dcheck!(!x_sign);
            return if x.is_zero() { ComparisonResult::Equal } else { ComparisonResult::GreaterThan };
        }
        if x.is_zero() {
            rt::dcheck!(!y_sign);
            return ComparisonResult::LessThan;
        }
        let double_bits = bit_cast::<usize, _>(y.p());
        let raw_exponent = (double_bits >> Double::PHYSICAL_SIGNIFICAND_SIZE) as i32 & 0x7FF;
        let mut mantissa = double_bits & Double::SIGNIFICAND_MASK;
        // Non-finite doubles are handled above.
        rt::dcheck!(raw_exponent != 0x7FF);
        let exponent = raw_exponent - 0x3FF;
        if exponent < 0 {
            // The absolute value of the double is less than 1. Only 0n has an
            // absolute value smaller than that, but we've already covered that case.
            rt::dcheck!(!BigIntBase::is_zero(&x));
            return absolute_greater(x_sign);
        }
        let x_length = x.length();
        let x_msd = x.digit(x_length.wrapping_sub(1));
        let msd_leading_zeros = count_leading_zeros_usize(x_msd);
        let x_bitlength = x_length.wrapping_mul(BigIntBase::DIGIT_BITS).wrapping_sub(msd_leading_zeros);
        let y_bitlength = (exponent + 1) as u32;
        if x_bitlength < y_bitlength {
            return absolute_less(x_sign);
        }
        if x_bitlength > y_bitlength {
            return absolute_greater(x_sign);
        }
        // At this point, we know that signs and bit lengths (i.e. position of
        // the most significant bit in exponent-free representation) are identical.
        // {x} is not zero, {y} is finite and not denormal.
        // Now we virtually convert the double to an integer by shifting its
        // mantissa according to its exponent, so it will align with the BigInt {x},
        // and then we compare them bit for bit until we find a difference or the
        // least significant bit.
        //                    <----- 52 ------> <-- virtual trailing zeroes -->
        // y / mantissa:     1yyyyyyyyyyyyyyyyy 0000000000000000000000000000000
        // x / digits:    0001xxxx xxxxxxxx xxxxxxxx ...
        //                    <-->          <------>
        //              msd_topbit         DIGIT_BITS
        //
        mantissa |= Double::HIDDEN_BIT;
        let mantissa_top_bit: u32 = 52; // 0-indexed.
        // 0-indexed position of {x}'s most significant bit within the {msd}.
        let msd_topbit = (BigIntBase::DIGIT_BITS - 1).wrapping_sub(msd_leading_zeros);
        rt::dcheck!(msd_topbit == (x_bitlength - 1) % BigIntBase::DIGIT_BITS);
        // Shifted chunk of {mantissa} for comparing with {digit}.
        // Number of unprocessed bits in {mantissa}. We'll keep them shifted to
        // the left (i.e. most significant part) of the underlying uint64_t.
        let mut remaining_mantissa_bits: u32 = 0;
        // First, compare the most significant digit against the beginning of
        // the mantissa.
        let mut compare_mantissa: usize;
        if msd_topbit < mantissa_top_bit {
            remaining_mantissa_bits = mantissa_top_bit - msd_topbit;
            compare_mantissa = mantissa.wrapping_shr(remaining_mantissa_bits);
            mantissa = mantissa.wrapping_shl(64u32.wrapping_sub(remaining_mantissa_bits));
        } else {
            rt::dcheck!(msd_topbit >= mantissa_top_bit);
            compare_mantissa = mantissa.wrapping_shl(msd_topbit - mantissa_top_bit);
            mantissa = 0;
        }
        if x_msd > compare_mantissa {
            return absolute_greater(x_sign);
        }
        if x_msd < compare_mantissa {
            return absolute_less(x_sign);
        }
        // Then, compare additional digits against any remaining mantissa bits.
        const { assert!(BigIntBase::MAX_LENGTH < MAX_INT as u32) };
        let mut digit_index = x_length.wrapping_sub(2) as i32;
        while digit_index >= 0 {
            if remaining_mantissa_bits > 0 {
                remaining_mantissa_bits = remaining_mantissa_bits.wrapping_sub(BigIntBase::DIGIT_BITS);
                if size_of::<usize>() != size_of::<usize>() {
                    compare_mantissa = mantissa.wrapping_shr(64 - BigIntBase::DIGIT_BITS);
                    // "& 63" to appease compilers. DIGIT_BITS is 32 here anyway.
                    mantissa = mantissa << (BigIntBase::DIGIT_BITS & 63);
                } else {
                    compare_mantissa = mantissa;
                    mantissa = 0;
                }
            } else {
                compare_mantissa = 0;
            }
            let digit = x.digit(digit_index as u32);
            if digit > compare_mantissa {
                return absolute_greater(x_sign);
            }
            if digit < compare_mantissa {
                return absolute_less(x_sign);
            }
            digit_index -= 1;
        }
        // Integer parts are equal; check whether {y} has a fractional part.
        if mantissa != 0 {
            rt::dcheck!(remaining_mantissa_bits > 0);
            return absolute_less(x_sign);
        }
        ComparisonResult::Equal
    }
}

pub unsafe fn right_trim_string(
    isolate: Ptr<Isolate>,
    string: DirectHandle<SeqOneByteString>,
    chars_allocated: i32,
    chars_written: i32,
) {
    rt::dcheck!(chars_written <= chars_allocated);
    if chars_written == chars_allocated {
        return;
    }
    let string_size = SeqOneByteString::size_for(chars_allocated);
    let needed_size = SeqOneByteString::size_for(chars_written);
    if needed_size < string_size && !HeapLayout::in_any_large_space(string.deref().base) {
        isolate.heap_mut().notify_object_size_change(
            string.deref().base,
            string_size,
            needed_size,
            ClearRecordedSlots::new(false),
        );
    }
    string.set_length_with_release_store_tag(chars_written as u32, RELEASE_STORE);
}

impl BigInt {
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        bigint: DirectHandle<Self>,
        radix: i32,
        should_throw: ShouldThrow,
    ) -> MaybeHandle<String> {
        if bigint.is_zero() {
            return MaybeHandle::from_handle(isolate.factory().zero_string());
        }
        let sign = bigint.sign();
        let chars_allocated: u32;
        let mut chars_written: u32;
        let result: Handle_2<SeqOneByteString>;
        if bigint.length() == 1 && radix == 10 {
            // Fast path for the most common case, to avoid call/dispatch overhead.
            // The logic is the same as what the full implementation does below,
            // just inlined and specialized for the preconditions.
            // Microbenchmarks rejoice!
            let mut digit = bigint.digit(0);
            let bit_length = BigIntBase::DIGIT_BITS.wrapping_sub(count_leading_zeros_usize(digit));
            let shift: u32 = 7;
            // This is Math.log2(10) * (1 << kShift), scaled just far enough to
            // make the computations below always precise (after rounding).
            let shifted_bits_per_char: u32 = 425;
            chars_allocated = (bit_length << shift) / shifted_bits_per_char + 1 + sign as u32;
            result = isolate
                .factory()
                .new_raw_one_byte_string(chars_allocated, AllocationType::Young, AllocationHint::new())
                .to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            let start = result.get_chars(no_gc);
            let mut out = start.offset(chars_allocated as isize);
            while digit != 0 {
                out = out.sub(1);
                *out.m() = (b'0' as usize + digit % 10) as u8;
                digit /= 10;
            }
            if sign {
                out = out.sub(1);
                *out.m() = b'-';
            }
            if out == start {
                chars_written = chars_allocated;
            } else {
                rt::dcheck!(start < out);
                // The result is one character shorter than predicted. This is
                // unavoidable, e.g. a 4-bit BigInt can be as big as "10" or as small as
                // "9", so we must allocate 2 characters for it, and will only later find
                // out whether all characters were used.
                chars_written = chars_allocated.wrapping_sub(rt::ptr_diff(out, start) as u32);
                rt::memmove(start.cast::<rt::c_void>(), out.cast::<rt::c_void>(), chars_written as usize);
                rt::memset(
                    start.offset(chars_written as isize).cast::<rt::c_void>(),
                    0i32,
                    chars_allocated.wrapping_sub(chars_written) as usize,
                );
            }
        } else {
            // Generic path, handles anything.
            rt::dcheck!(radix >= 2 && radix <= 36);
            chars_allocated = to_string_result_length(bigint.digits(), radix, sign);
            if chars_allocated > String::MAX_LENGTH {
                if matches!(should_throw, ShouldThrow::ThrowOnError) {
                    isolate.throw(
                        isolate.factory().new_invalid_string_length_error().deref_object(),
                        Ptr::null(),
                        false,
                    );
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                } else {
                    return MaybeHandle::new();
                }
            }
            result = isolate
                .factory()
                .new_raw_one_byte_string(chars_allocated, AllocationType::Young, AllocationHint::new())
                .to_handle_checked();
            chars_written = chars_allocated;
            let no_gc = DisallowGarbageCollection::new();
            let characters = result.get_chars(no_gc).cast::<i8>();
            let mut digits = bigint.digits();
            let status = isolate.bigint_processor().to_string(characters, chars_written.p(), digits.p(), radix, sign);
            if matches!(status, Status::Interrupted) {
                isolate.terminate_execution();
                return MaybeHandle::new();
            }
        }
        // Right-trim any over-allocation (which can happen due to conservative
        // estimates).
        right_trim_string(isolate, DirectHandle::from_handle(result), chars_allocated as i32, chars_written as i32);
        MaybeHandle::from_handle(result)
    }

    /// Like the above, but adapted for the needs of producing error messages:
    /// doesn't care about termination requests, and returns a default string
    /// for inputs beyond a relatively low upper bound.
    pub unsafe fn no_side_effects_to_string(isolate: Ptr<Isolate>, bigint: DirectHandle<Self>) -> DirectHandle<String> {
        if bigint.is_zero() {
            return DirectHandle::from_handle_internalized_string(isolate.factory().zero_string());
        }
        // The threshold is chosen such that the operation will be fast enough to
        // not need interrupt checks. This function is meant for producing human-
        // readable error messages, so super-long results aren't useful anyway.
        if bigint.length() > 100 {
            return DirectHandle::from_handle(isolate.factory().new_string_from_static_chars::<22>(
                Ptr::new(rt::literal(b"<a very large BigInt>\0")),
                AllocationType::Young,
            ));
        }
        let chars_allocated = to_string_result_length(bigint.digits(), 10, bigint.sign());
        rt::dcheck!(chars_allocated <= String::MAX_LENGTH);
        let result = <DirectHandle<SeqOneByteString>>::from_handle(
            isolate
                .factory()
                .new_raw_one_byte_string(chars_allocated, AllocationType::Young, AllocationHint::new())
                .to_handle_checked(),
        );
        let mut chars_written = chars_allocated;
        let no_gc = DisallowGarbageCollection::new();
        let characters = result.get_chars(no_gc).cast::<i8>();
        let mut digits = bigint.digits();
        // Resetting the budget should be enough to make sure the following ToString()
        // can complete without checking for (termination) interrupt requests.
        isolate.bigint_processor().reset_interrupt_check_budget();
        isolate.bigint_processor().to_string(characters, chars_written.p(), digits.p(), 10, bigint.sign());
        // DCHECK_EQ(status, bigint::Status::kOk);
        right_trim_string(isolate, result, chars_allocated as i32, chars_written as i32);
        DirectHandle::from_direct_handle_seq_one_byte_string(result)
    }

    pub unsafe fn from_number(
        isolate: Ptr<Isolate>,
        number: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeHandle<Self> {
        rt::dcheck!(is_number(number.deref_object()));
        if HeapObject::is_smi_object(number.deref_object()) {
            return MaybeHandle::from_handle(MutableBigInt::new_from_int(isolate, Smi::to_int(number.deref_object())));
        }
        let value = cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(number.deref_object()).value();
        if !isfinite_f64(value) || double_to_integer(value) != value {
            throw_new_error_4!(isolate, new_range_error_with_args_object(MessageTemplate::BigIntFromNumber, number));
        }
        MaybeHandle::from_handle(MutableBigInt::new_from_double(isolate, value))
    }

    /// ECMAScript's ToBigInt (throws for Number input)
    pub unsafe fn from_object_direct_handle(
        isolate: Ptr<Isolate>,
        mut obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        if is_js_receiver(obj.deref_object()) {
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_6!(
                obj.p(),
                JSReceiver::to_primitive_direct_handle(
                    isolate,
                    cast::<JSReceiver, Object, _, _>(obj),
                    ToPrimitiveHint::Number
                )
            );
        }
        if is_boolean(obj.deref_object()) {
            return MaybeDirectHandle::from_handle::<Self, _>(MutableBigInt::new_from_int(
                isolate,
                Object::boolean_value(obj.deref_object(), isolate) as i32,
            ));
        }
        if is_bigint(obj.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(cast::<Self, Object, _, DirectHandle<Self>>(obj));
        }
        if is_string(obj.deref_object()) {
            let mut n = <DirectHandle<Self>>::new();
            if !string_to_bigint(isolate, cast::<String, Object, _, _>(obj)).to_handle_direct_handle(n.p()) {
                if isolate.has_exception() {
                    return MaybeDirectHandle::new();
                } else {
                    let mut str_ = cast::<String, Object, _, DirectHandle<String>>(obj);
                    let max_rendered_length: u32 = 1000;
                    if str_.length() > max_rendered_length {
                        let factory = isolate.factory();
                        let prefix = <DirectHandle<String>>::from_handle(factory.new_proper_sub_string(
                            str_,
                            0,
                            max_rendered_length,
                        ));
                        let ellipsis = <DirectHandle<SeqTwoByteString>>::from_handle(
                            factory
                                .new_raw_two_byte_string(1, AllocationType::Young, AllocationHint::new())
                                .to_handle_checked(),
                        );
                        ellipsis.seq_two_byte_string_set(0, 0x2026);
                        // TODO(42203211): The cast below should not be necessary. Let's
                        // remove it, when NewConsString is not templatized by the handle
                        // type.
                        str_ = factory
                            .new_cons_string_left_direct_handle(
                                prefix,
                                cast::<String, SeqTwoByteString, _, _>(ellipsis),
                                AllocationType::Young,
                            )
                            .to_handle_checked();
                    }
                    throw_new_error!(
                        isolate,
                        new_syntax_error_with_args_direct_handle(MessageTemplate::BigIntFromObject, str_)
                    );
                }
            }
            return MaybeDirectHandle::from_direct_handle(n);
        }
        throw_new_error!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::BigIntFromObject, obj)
        );
    }

    pub unsafe fn from_object_handle(isolate: Ptr<Isolate>, mut obj: Handle<Object>) -> MaybeHandle<Self> {
        if is_js_receiver(obj.deref_object()) {
            if !JSReceiver::to_primitive_handle(isolate, cast::<JSReceiver, Object, _, _>(obj), ToPrimitiveHint::Number)
                .to_2(obj.p())
            {
                // DCHECK((isolate)->has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        if is_boolean(obj.deref_object()) {
            return MaybeHandle::from_handle(MutableBigInt::new_from_int(
                isolate,
                Object::boolean_value(obj.deref_object(), isolate) as i32,
            ));
        }
        if is_bigint(obj.deref_object()) {
            return MaybeHandle::from_handle(cast::<Self, Object, _, Handle_2<Self>>(obj));
        }
        if is_string(obj.deref_object()) {
            let mut n = Handle_2::<Self>::new();
            if !string_to_bigint(isolate, DirectHandle::from_handle(cast::<String, Object, _, Handle_2<String>>(obj)))
                .to_handle(n.p())
            {
                if isolate.has_exception() {
                    return MaybeHandle::new();
                } else {
                    let mut str_ =
                        <DirectHandle<String>>::from_handle(cast::<String, Object, _, Handle_2<String>>(obj));
                    let max_rendered_length: u32 = 1000;
                    if str_.length() > max_rendered_length {
                        let factory = isolate.factory();
                        let prefix = <DirectHandle<String>>::from_handle(factory.new_proper_sub_string(
                            str_,
                            0,
                            max_rendered_length,
                        ));
                        let ellipsis = <DirectHandle<SeqTwoByteString>>::from_handle(
                            factory
                                .new_raw_two_byte_string(1, AllocationType::Young, AllocationHint::new())
                                .to_handle_checked(),
                        );
                        ellipsis.seq_two_byte_string_set(0, 0x2026);
                        // TODO(42203211): The cast below should not be necessary. Let's
                        // remove it, when NewConsString is not templatized by the handle
                        // type.
                        str_ = factory
                            .new_cons_string_left_direct_handle(
                                prefix,
                                cast::<String, SeqTwoByteString, _, _>(ellipsis),
                                AllocationType::Young,
                            )
                            .to_handle_checked();
                    }
                    throw_new_error_4!(
                        isolate,
                        new_syntax_error_with_args_direct_handle(MessageTemplate::BigIntFromObject, str_)
                    );
                }
            }
            return MaybeHandle::from_handle(n);
        }
        throw_new_error_4!(isolate, new_type_error_with_args_object_handle(MessageTemplate::BigIntFromObject, obj));
    }

    /// "The Number value for x", see:
    /// https://tc39.es/ecma262/#sec-ecmascript-language-types-number-type
    /// Returns a Smi or HeapNumber.
    pub unsafe fn to_number(isolate: Ptr<Isolate>, x: DirectHandle<Self>) -> DirectHandle<Number, Handle<Number>> {
        if x.is_zero() {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::zero(), isolate));
        }
        if x.length() == 1 && x.digit(0) < Smi::MAX_VALUE as usize {
            let mut value = x.digit(0) as i32;
            if x.sign() {
                value = value.wrapping_neg();
            }
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(value), isolate));
        }
        let result = MutableBigInt::to_double(DirectHandle::from_direct_handle_bigint(x));
        DirectHandle::from_handle_heap_number(isolate.factory().new_heap_number_young(result))
    }
}

impl MutableBigInt {
    pub unsafe fn to_double(x: DirectHandle<BigIntBase>) -> f64 {
        if x.is_zero() {
            return 0.0;
        }
        let x_length = x.length();
        let x_msd = x.digit(x_length.wrapping_sub(1));
        let msd_leading_zeros = count_leading_zeros_usize(x_msd);
        let x_bitlength = x_length.wrapping_mul(BigIntBase::DIGIT_BITS).wrapping_sub(msd_leading_zeros);
        if x_bitlength > 1024 {
            return if x.sign() { -f64::INFINITY } else { f64::INFINITY };
        }
        let mut exponent = x_bitlength.wrapping_sub(1) as usize;
        // We need the most significant bit shifted to the position of a double's
        // "hidden bit". We also need to hide that MSB, so we shift it out.
        let mut current_digit = x_msd;
        let mut digit_index = x_length.wrapping_sub(1);
        let shift = msd_leading_zeros.wrapping_add(1) + (64 - BigIntBase::DIGIT_BITS);
        rt::dcheck!(1 <= shift);
        rt::dcheck!(shift <= 64);
        let mut mantissa: usize = if shift == 64 { 0 } else { current_digit.wrapping_shl(shift) };
        mantissa >>= 12;
        let mut mantissa_bits_unset = shift.wrapping_sub(12) as i32;
        // If not all mantissa bits are defined yet, get more digits as needed.
        if mantissa_bits_unset >= BigIntBase::DIGIT_BITS as i32 && digit_index > 0 {
            digit_index -= 1;
            current_digit = x.digit(digit_index);
            mantissa |= current_digit.wrapping_shl(mantissa_bits_unset as u32 - BigIntBase::DIGIT_BITS);
            mantissa_bits_unset -= BigIntBase::DIGIT_BITS as i32;
        }
        if mantissa_bits_unset > 0 && digit_index > 0 {
            rt::dcheck!((mantissa_bits_unset as i128) < BigIntBase::DIGIT_BITS as i128);
            digit_index -= 1;
            current_digit = x.digit(digit_index);
            mantissa |= current_digit.wrapping_shr(BigIntBase::DIGIT_BITS.wrapping_sub(mantissa_bits_unset as u32));
            mantissa_bits_unset -= BigIntBase::DIGIT_BITS as i32;
        }
        // If there are unconsumed digits left, we may have to round.
        let rounding = Self::decide_rounding(x, mantissa_bits_unset, digit_index as i32, current_digit);
        if matches!(rounding, MutableBigIntRounding::RoundUp)
            || (matches!(rounding, MutableBigIntRounding::Tie) && (mantissa & 1) == 1)
        {
            mantissa = mantissa.wrapping_add(1);
            // Incrementing the mantissa can overflow the mantissa bits. In that case
            // the new mantissa will be all zero (plus hidden bit).
            if mantissa >> Double::PHYSICAL_SIGNIFICAND_SIZE != 0 {
                mantissa = 0;
                exponent = exponent.wrapping_add(1);
                // Incrementing the exponent can overflow too.
                if exponent > 1023 {
                    return if x.sign() { -f64::INFINITY } else { f64::INFINITY };
                }
            }
        }
        // Assemble the result.
        let sign_bit: usize = if x.sign() { 1 << 63 } else { 0 };
        exponent = exponent.wrapping_add(0x3FF) << Double::PHYSICAL_SIGNIFICAND_SIZE;
        let double_bits = sign_bit | exponent | mantissa;
        bit_cast(double_bits.p())
    }

    /// This is its own function to simplify control flow. The meaning of the
    /// parameters is defined by {to_double}'s local variable usage.
    pub unsafe fn decide_rounding(
        x: DirectHandle<BigIntBase>,
        mantissa_bits_unset: i32,
        mut digit_index: i32,
        mut current_digit: usize,
    ) -> MutableBigIntRounding {
        if mantissa_bits_unset > 0 {
            return MutableBigIntRounding::RoundDown;
        }
        let top_unconsumed_bit: i32 = if mantissa_bits_unset < 0 {
            // There are unconsumed bits in {current_digit}.
            mantissa_bits_unset.wrapping_neg().wrapping_sub(1)
        } else {
            rt::dcheck!(mantissa_bits_unset == 0);
            // {current_digit} fit the mantissa exactly; look at the next digit.
            if digit_index == 0 {
                return MutableBigIntRounding::RoundDown;
            }
            digit_index = digit_index.wrapping_sub(1);
            current_digit = x.digit(digit_index as u32);
            (BigIntBase::DIGIT_BITS - 1) as i32
        };
        // If the most significant remaining bit is 0, round down.
        let mut bitmask: usize = 1usize.wrapping_shl(top_unconsumed_bit as u32);
        if (current_digit & bitmask) == 0 {
            return MutableBigIntRounding::RoundDown;
        }
        // If any other remaining bit is set, round up.
        bitmask = bitmask.wrapping_sub(1);
        if (current_digit & bitmask) != 0 {
            return MutableBigIntRounding::RoundUp;
        }
        while digit_index > 0 {
            digit_index -= 1;
            if x.digit(digit_index as u32) != 0 {
                return MutableBigIntRounding::RoundUp;
            }
        }
        MutableBigIntRounding::Tie
    }

    // Internal helpers.

    /// Internal helpers.
    /// Adds 1 to the absolute value of {x} and sets the result's sign to {sign}.
    /// {result_storage} is optional; if present, it will be used to store the
    /// result, otherwise a new BigInt will be allocated for the result.
    /// {result_storage} and {x} may refer to the same BigInt for in-place
    /// modification.
    pub unsafe fn absolute_add_one(
        isolate: Ptr<Isolate>,
        x: DirectHandle<BigIntBase>,
        sign: bool,
        result_storage: Tagged<Self>,
    ) -> MaybeHandle<Self> {
        let input_length = x.length();
        // The addition will overflow into a new digit if all existing digits are
        // at maximum.
        let mut will_overflow = true;
        for i in 0..input_length {
            if !Self::digit_ismax(x.digit(i)) {
                will_overflow = false;
                break;
            }
        }
        let result_length = input_length.wrapping_add(will_overflow as u32);
        let mut result = Handle_2::with_object(result_storage, isolate);
        if result_storage.base.is_null() {
            if !Self::make_isolate(isolate, result_length, AllocationType::Young).to_handle(result.p()) {
                return MaybeHandle::new();
            }
            // DCHECK(result->length() == result_length);
        }
        if input_length == 0 {
            result.set_digit(0, 1);
        } else if input_length == 1 && !will_overflow {
            result.set_digit(0, x.digit(0).wrapping_add(1));
        } else {
            add_one(result.rw_digits(), x.digits());
        }
        result.set_sign(sign);
        MaybeHandle::from_handle(result)
    }

    /// Subtracts 1 from the absolute value of {x}. {x} must not be zero.
    pub unsafe fn absolute_sub_one(isolate: Ptr<Isolate>, x: DirectHandle<BigIntBase>) -> Handle_2<Self> {
        // DCHECK(!x->is_zero());
        let length = x.length();
        let result = Self::make_isolate(isolate, length, AllocationType::Young).to_handle_checked();
        if length == 1 {
            result.set_digit(0, x.digit(0).wrapping_sub(1));
        } else {
            subtract_one(result.rw_digits(), x.digits());
        }
        result
    }
}

pub unsafe fn terminate(isolate: Ptr<Isolate>) { isolate.terminate_execution(); }

/// {LocalIsolate} doesn't support interruption or termination.
pub unsafe fn terminate_local_isolate(isolate: Ptr<LocalIsolate>) { unreachable!() }

impl BigInt {
    pub unsafe fn allocate_isolate(
        isolate: Ptr<Isolate>,
        accumulator: Ptr<FromStringAccumulator>,
        negative: bool,
        allocation: AllocationType,
    ) -> MaybeHandle<Self> {
        let digits = accumulator.result_length();
        // DCHECK_LE(digits, kMaxLength);
        let result = MutableBigInt::make_isolate(isolate, digits, allocation).to_handle_checked();
        let status = isolate.bigint_processor().from_string(result.rw_digits(), accumulator);
        if matches!(status, Status::Interrupted) {
            terminate(isolate);
            return MaybeHandle::new();
        }
        if digits > 0 {
            result.set_sign(negative);
        }
        MaybeHandle::from_handle(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn allocate_local_isolate(
        isolate: Ptr<LocalIsolate>,
        accumulator: Ptr<FromStringAccumulator>,
        negative: bool,
        allocation: AllocationType,
    ) -> MaybeHandle<Self> {
        let digits = accumulator.result_length();
        // DCHECK_LE(digits, kMaxLength);
        let result = MutableBigInt::make_local_isolate(isolate, digits, allocation).to_handle_checked();
        let status = isolate.bigint_processor().from_string(result.rw_digits(), accumulator);
        if matches!(status, Status::Interrupted) {
            terminate_local_isolate(isolate);
            return MaybeHandle::new();
        }
        if digits > 0 {
            result.set_sign(negative);
        }
        MaybeHandle::from_handle(MutableBigInt::make_immutable_handle(result))
    }
}

rt::forward!(BigInt as Allocate<Isolate>: allocate(isolate: Ptr<Isolate>, accumulator: Ptr<FromStringAccumulator>, negative: bool, allocation: AllocationType) -> MaybeHandle<BigInt> = Self::allocate_isolate);
rt::forward!(BigInt as Allocate<LocalIsolate>: allocate(isolate: Ptr<LocalIsolate>, accumulator: Ptr<FromStringAccumulator>, negative: bool, allocation: AllocationType) -> MaybeHandle<BigInt> = Self::allocate_local_isolate);

impl BigInt {
    /// Special functions for ValueSerializer/ValueDeserializer:
    /// The serialization format MUST NOT CHANGE without updating the format
    /// version in value-serializer.cc!
    pub unsafe fn get_bitfield_for_serialization(&self) -> u32 {
        // In order to make the serialization format the same on 32/64 bit builds,
        // we convert the length-in-digits to length-in-bytes for serialization.
        // Being able to do this depends on having enough LengthBitsForSerialization:
        const { assert!(BigIntBase::MAX_LENGTH * BigIntBase::DIGIT_SIZE <= BitField::<u32, 1, 31, u32>::MAX) };
        let bytelength = self.length().wrapping_mul(BigIntBase::DIGIT_SIZE);
        <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(self.sign())
            | BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                bytelength,
            )
    }

    pub unsafe fn digits_byte_length_for_bitfield(bitfield: u32) -> usize {
        BitField::<u32, 1, 31, u32>::decode::<{ BIT_FIELD_MASK_1 }, { BIT_FIELD_SHIFT_1 }>(bitfield) as usize
    }

    /// Serialize the raw digits. {storage_length} is expected to be
    /// {digits_byte_length_for_bitfield(get_bitfield_for_serialization())}.
    /// The serialization format MUST NOT CHANGE without updating the format
    /// version in value-serializer.cc!
    pub unsafe fn serialize_digits(&self, storage: Ptr<u8>, storage_length: usize) {
        let num_digits_to_write = storage_length / BigIntBase::DIGIT_SIZE as usize;
        // {storage_length} should have been computed from {length()}.
        rt::dcheck!(num_digits_to_write == BigIntBase::length(self) as usize);
        rt::memcpy(
            storage.cast::<rt::c_void>(),
            self.raw_digits_mut().cast::<rt::c_void>(),
            num_digits_to_write * BigIntBase::DIGIT_SIZE as usize,
        );
    }

    /// The serialization format MUST NOT CHANGE without updating the format
    /// version in value-serializer.cc!
    pub unsafe fn from_serialized_digits(
        isolate: Ptr<Isolate>,
        bitfield: u32,
        digits_storage: Vector<u8>,
    ) -> MaybeDirectHandle<Self> {
        let bytelength = BitField::<u32, 1, 31, u32>::decode::<{ BIT_FIELD_MASK_1 }, { BIT_FIELD_SHIFT_1 }>(bitfield);
        // DCHECK_EQ(static_cast<uint32_t>(digits_storage.length()), bytelength);
        let sign = <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(bitfield);
        let length = bytelength.wrapping_add(BigIntBase::DIGIT_SIZE).wrapping_sub(1) / BigIntBase::DIGIT_SIZE; // Round up.
        // There is no -0n. Reject corrupted serialized data.
        if length == 0 && sign == true {
            return MaybeDirectHandle::new();
        }
        let result = cast::<MutableBigInt, FreshlyAllocatedBigInt, _, Handle_2<MutableBigInt>>(
            isolate.factory().new_bigint::<Isolate>(length, AllocationType::Young),
        );
        result.initialize_bitfield(sign, length);
        let digits = result.raw_digits_mut().cast::<UnalignedValueMember<usize, 8>>();
        rt::memcpy(digits.cast::<rt::c_void>(), digits_storage.begin().cast::<rt::c_void>(), bytelength as usize);
        let padding_start = Ptr::new((digits.raw() as usize).wrapping_add(bytelength as usize) as *mut rt::c_void);
        rt::memset(padding_start, 0i32, (length * BigIntBase::DIGIT_SIZE).wrapping_sub(bytelength) as usize);
        MaybeDirectHandle::from_handle::<Self, _>(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn as_int_n(isolate: Ptr<Isolate>, n: usize, x: DirectHandle<Self>) -> DirectHandle<Self> {
        if x.is_zero() || n > BigIntBase::MAX_BITS as usize {
            return x;
        }
        if n == 0 {
            return DirectHandle::from_handle(MutableBigInt::zero(isolate, AllocationType::Young));
        }
        let needed_length = as_int_n_result_length(x.digits(), x.sign(), n as u32);
        if needed_length < 0 {
            return x;
        }
        let result =
            MutableBigInt::make_isolate(isolate, needed_length as u32, AllocationType::Young).to_handle_checked();
        let negative = as_int_n(result.rw_digits(), x.digits(), x.sign(), n as u32);
        result.set_sign(negative);
        DirectHandle::from_handle(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn as_uint_n(isolate: Ptr<Isolate>, n: usize, x: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        if x.is_zero() {
            return MaybeDirectHandle::from_direct_handle(x);
        }
        if n == 0 {
            return MaybeDirectHandle::from_handle::<Self, _>(MutableBigInt::zero(isolate, AllocationType::Young));
        }
        let result: Handle_2<MutableBigInt>;
        if x.sign() {
            if n > BigIntBase::MAX_BITS as usize {
                return MaybeDirectHandle::from_maybe_handle(throw_bigint_too_big::<Self>(isolate));
            }
            let result_length = as_uint_n_neg_result_length(n as u32);
            result = MutableBigInt::make_isolate(isolate, result_length, AllocationType::Young).to_handle_checked();
            as_uint_n_neg(result.rw_digits(), x.digits(), n as u32);
        } else {
            if n >= BigIntBase::MAX_BITS as usize {
                return MaybeDirectHandle::from_direct_handle(x);
            }
            let result_length = as_uint_n_pos_result_length(x.digits(), n as u32);
            if result_length < 0 {
                return MaybeDirectHandle::from_direct_handle(x);
            }
            result =
                MutableBigInt::make_isolate(isolate, result_length as u32, AllocationType::Young).to_handle_checked();
            as_uint_n_pos(result.rw_digits(), x.digits(), n as u32);
        }
        rt::dcheck!(!BigIntBase::sign(&result));
        MaybeDirectHandle::from_handle::<Self, _>(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn from_int64_isolate(isolate: Ptr<Isolate>, n: isize, allocation: AllocationType) -> Handle_2<Self> {
        if n == 0 {
            return MutableBigInt::zero(isolate, allocation);
        }
        let length: u32 = 64 / BigIntBase::DIGIT_BITS;
        let result = cast::<MutableBigInt, FreshlyAllocatedBigInt, _, Handle_2<MutableBigInt>>(
            isolate.factory().new_bigint::<Isolate>(length, allocation),
        );
        let sign = n < 0;
        result.initialize_bitfield(sign, length);
        let absolute: usize = if !sign {
            n as usize
        } else if n == isize::MIN {
            isize::MAX as usize + 1
        } else {
            n.wrapping_neg() as usize
        };
        result.set_64_bits(absolute);
        MutableBigInt::make_immutable_handle(result)
    }

    pub unsafe fn from_int64_local_isolate(
        isolate: Ptr<LocalIsolate>,
        n: isize,
        allocation: AllocationType,
    ) -> Handle_2<Self> {
        if n == 0 {
            return MutableBigInt::zero(isolate, allocation);
        }
        let length: u32 = 64 / BigIntBase::DIGIT_BITS;
        let result = cast::<MutableBigInt, FreshlyAllocatedBigInt, _, Handle_2<MutableBigInt>>(
            isolate.factory().new_bigint::<LocalIsolate>(length, allocation),
        );
        let sign = n < 0;
        result.initialize_bitfield(sign, length);
        let absolute: usize = if !sign {
            n as usize
        } else if n == isize::MIN {
            isize::MAX as usize + 1
        } else {
            n.wrapping_neg() as usize
        };
        result.set_64_bits(absolute);
        MutableBigInt::make_immutable_handle(result)
    }

    pub unsafe fn from_uint64_isolate(isolate: Ptr<Isolate>, n: usize, allocation: AllocationType) -> Handle_2<Self> {
        if n == 0 {
            return MutableBigInt::zero(isolate, allocation);
        }
        let length: u32 = 64 / BigIntBase::DIGIT_BITS;
        let result = cast::<MutableBigInt, FreshlyAllocatedBigInt, _, Handle_2<MutableBigInt>>(
            isolate.factory().new_bigint::<Isolate>(length, allocation),
        );
        result.initialize_bitfield(false, length);
        result.set_64_bits(n);
        MutableBigInt::make_immutable_handle(result)
    }

    pub unsafe fn from_uint64_local_isolate(
        isolate: Ptr<LocalIsolate>,
        n: usize,
        allocation: AllocationType,
    ) -> Handle_2<Self> {
        if n == 0 {
            return MutableBigInt::zero(isolate, allocation);
        }
        let length: u32 = 64 / BigIntBase::DIGIT_BITS;
        let result = cast::<MutableBigInt, FreshlyAllocatedBigInt, _, Handle_2<MutableBigInt>>(
            isolate.factory().new_bigint::<LocalIsolate>(length, allocation),
        );
        result.initialize_bitfield(false, length);
        result.set_64_bits(n);
        MutableBigInt::make_immutable_handle(result)
    }

    pub unsafe fn from_words64(
        isolate: Ptr<Isolate>,
        sign_bit: i32,
        words64_count: u32,
        words: Ptr<usize>,
    ) -> MaybeDirectHandle<Self> {
        if words64_count > BigIntBase::MAX_LENGTH / (64 / BigIntBase::DIGIT_BITS) {
            return MaybeDirectHandle::from_maybe_handle(throw_bigint_too_big::<Self>(isolate));
        }
        if words64_count == 0 {
            return MaybeDirectHandle::from_handle::<Self, _>(MutableBigInt::zero(isolate, AllocationType::Young));
        }
        const { assert!(BigIntBase::DIGIT_BITS == 64 || BigIntBase::DIGIT_BITS == 32) };
        let mut length: u32 = 64 / BigIntBase::DIGIT_BITS * words64_count;
        rt::dcheck!(length > 0);
        if BigIntBase::DIGIT_BITS == 32 && (*words.offset((words64_count - 1) as isize) as u64) < 1 << 32 {
            length = length.wrapping_sub(1);
        }
        let mut result = Handle_2::<MutableBigInt>::new();
        if !MutableBigInt::make_isolate(isolate, length, AllocationType::Young).to_handle(result.p()) {
            return MaybeDirectHandle::new();
        }
        result.set_sign(sign_bit != 0);
        if BigIntBase::DIGIT_BITS == 64 {
            for i in 0..length {
                result.set_digit(i, *words.offset(i as isize));
            }
        } else {
            let mut i: u32 = 0;
            while i < length {
                let lo = *words.offset((i / 2) as isize);
                let hi = *words.offset((i / 2) as isize) >> 32;
                result.set_digit(i, lo);
                if i + 1 < length {
                    result.set_digit(i + 1, hi);
                }
                i = i.wrapping_add(2);
            }
        }
        MaybeDirectHandle::from_handle::<Self, _>(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn words64_count(&self) -> u32 {
        const { assert!(BigIntBase::DIGIT_BITS == 64 || BigIntBase::DIGIT_BITS == 32) };
        self.length()
            .wrapping_add(if BigIntBase::DIGIT_BITS == 32 && self.length() % 2 == 1 { 1i32 } else { 0i32 } as u32)
    }

    pub unsafe fn to_words_array64(&self, sign_bit: Ptr<i32>, words64_count: Ptr<u32>, words: Ptr<usize>) {
        rt::dcheck!(!sign_bit.is_null());
        rt::dcheck!(!words64_count.is_null());
        *sign_bit.m() = self.sign() as i32;
        let mut available_words = *words64_count;
        *words64_count.m() = self.words64_count();
        if available_words == 0 {
            return;
        }
        rt::dcheck!(!words.is_null());
        let len = self.length();
        if BigIntBase::DIGIT_BITS == 64 {
            let mut i: u32 = 0;
            while i < len && i < available_words {
                *words.offset(i as isize).m() = self.digit(i);
                i += 1;
            }
        } else {
            let mut i: u32 = 0;
            while i < len && available_words > 0 {
                let lo = self.digit(i);
                let hi: usize = if i + 1 < len { self.digit(i + 1) } else { 0 };
                *words.offset((i / 2) as isize).m() = lo | (hi << 32);
                available_words -= 1;
                i = i.wrapping_add(2);
            }
        }
    }
}

impl MutableBigInt {
    /// Returns the least significant 64 bits, simulating two's complement
    /// representation.
    pub unsafe fn get_raw_bits(x: Ptr<BigIntBase>, lossless: Ptr<bool>) -> usize {
        if !lossless.is_null() {
            *lossless.m() = true;
        }
        if x.is_zero() {
            return 0;
        }
        let len = x.length();
        const { assert!(BigIntBase::DIGIT_BITS == 64 || BigIntBase::DIGIT_BITS == 32) };
        if !lossless.is_null() && len > 64 / BigIntBase::DIGIT_BITS {
            *lossless.m() = false;
        }
        let mut raw = x.digit(0);
        if BigIntBase::DIGIT_BITS == 32 && len > 1 {
            raw |= x.digit(1) << 32;
        }
        // Simulate two's complement. MSVC dislikes "-raw".
        if x.sign() { (!raw).wrapping_add(1) } else { raw }
    }
}

impl BigInt {
    pub unsafe fn as_int64(&self, lossless: Ptr<bool>) -> isize {
        let raw = MutableBigInt::get_raw_bits(self.p().cast(), lossless);
        let result = raw as isize;
        if !lossless.is_null() && (result < 0) != self.sign() {
            *lossless.m() = false;
        }
        result
    }

    pub unsafe fn as_uint64(&self, lossless: Ptr<bool>) -> usize {
        let result = MutableBigInt::get_raw_bits(self.p().cast(), lossless);
        if !lossless.is_null() && self.sign() {
            *lossless.m() = false;
        }
        result
    }
}

impl MutableBigInt {
    pub unsafe fn set_64_bits(&self, bits: usize) {
        const { assert!(BigIntBase::DIGIT_BITS == 64 || BigIntBase::DIGIT_BITS == 32) };
        if BigIntBase::DIGIT_BITS == 64 {
            self.set_digit(0, bits);
        } else {
            self.set_digit(0, bits & 0xFFFFFFFF);
            self.set_digit(1, bits >> 32);
        }
    }
}

impl BigIntBase {
    pub unsafe fn bigint_base_short_print(&self, os: Ptr<ostream>) {
        if self.sign() {
            print_str(os, c"-".p());
        }
        let len = self.length();
        if len == 0 {
            print_str(os, c"0".p());
            return;
        }
        if len > 1 {
            print_str(os, c"...".p());
        }
        os.shl_usize(self.digit(0));
    }
}

pub unsafe fn mutable_bigint_absolute_add_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    let r = result.rw_digits();
    let top_digit = add_digits_(r, x.digits(), y.digits());
    // Our result size prediction for addition is currently not very precise,
    // so the top digit is very often zero.
    // TODO(jkummerow): Consider predicting the result size more precisely.
    MutableBigInt::canonicalize_with_length(result, r.len(), top_digit);
}

pub unsafe fn mutable_bigint_absolute_sub_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    let r = result.rw_digits();
    let top_digit = subtract_digits_(r, x.digits(), y.digits());
    MutableBigInt::canonicalize_with_length(result, r.len(), top_digit);
}

/// Returns 0 if it succeeded to obtain the result of multiplication.
/// Returns 1 if the computation is interrupted.
pub unsafe fn mutable_bigint_absolute_mul_and_canonicalize(
    result_addr: usize,
    x_addr: usize,
    y_addr: usize,
    isolate_addr: usize,
) -> i32 {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    let mut x_2 = x.digits();
    let mut y_2 = y.digits();
    let mut z = result.rw_digits();
    let pair { first: success, second: top_digit } = multiply_small(z.p(), x_2.p(), y_2.p());
    if success {
        MutableBigInt::canonicalize_with_length(result, z.len(), top_digit);
        return 0;
    }
    let isolate = Ptr::new(isolate_addr as *mut Isolate);
    let status = isolate.bigint_processor().multiply_large(z.p(), x_2.p(), y_2.p());
    if matches!(status, Status::Interrupted) {
        return 1;
    }
    MutableBigInt::canonicalize_with_length(result, z.len(), z.msd());
    0
}

pub unsafe fn mutable_bigint_absolute_div_and_canonicalize(
    result_addr: usize,
    x_addr: usize,
    y_addr: usize,
    isolate_addr: usize,
) -> i32 {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    rt::dcheck!(BigIntBase::length(&result) >= divide_result_length(BigIntBase::digits(&x), BigIntBase::digits(&y)));
    let mut x_2 = x.digits();
    let mut y_2 = y.digits();
    let mut z = result.rw_digits();
    let pair { first: success, second: top_digit } = divide_small(z.p(), x_2, y_2.p());
    if success {
        MutableBigInt::canonicalize_with_length(result, z.len(), top_digit);
        return 0;
    }
    let isolate = Ptr::new(isolate_addr as *mut Isolate);
    let status = isolate.bigint_processor().divide_large(z.p(), x_2.p(), y_2.p());
    if matches!(status, Status::Interrupted) {
        return 1;
    }
    MutableBigInt::canonicalize_with_length(result, z.len(), z.msd());
    0
}

pub unsafe fn mutable_bigint_absolute_mod_and_canonicalize(
    result_addr: usize,
    x_addr: usize,
    y_addr: usize,
    isolate_addr: usize,
) -> i32 {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    // Check for the cached fast path first. This code is tuned to avoid
    // overhead, which includes ordering operations such that as little
    // spilling as possible is necessary.
    let isolate = Ptr::new(isolate_addr as *mut Isolate);
    let heap = isolate.heap_mut();
    if y.base.base.eq(heap.cached_bigint_divisor().base) {
        let mut x_2 = x.digits();
        let processor = isolate.bigint_processor();
        if x_2.len() <= 2u32.wrapping_mul(processor.get_cached_divisor().len()) {
            let mut z = result.rw_digits();
            let top_digit = processor.cached_mod(z.p(), x_2.p());
            MutableBigInt::canonicalize_with_length(result, z.len(), top_digit);
            return 0;
        }
        // Note for future improvements: it might be nice to support bigger
        // X.len(), e.g. by proceeding in two steps, or by caching a larger
        // inverse (and perhaps only using parts of it as needed).
    } else {
        let processor = isolate.bigint_processor();
        let mut y_2 = y.digits();
        if y.base.base.eq(heap.next_cached_bigint_divisor().base) {
            // If we didn't have a cache hit, see if it's time to cache the current
            // divisor now. Only cache divisors that we see a lot.
            if processor.inc_divisor_count() == CACHING_THRESHOLD {
                sbxcheck!(
                    y_2.len() >= 2 && y_2.len() <= Processor::MAX_CACHED_MOD_DIVISOR_SIZE,
                    c"Y.len() >= 2 && Y.len() <= bigint::Processor::kMaxCachedModDivisorSize"
                );
                heap.set_cached_bigint_divisor_bigint(y);
                if matches!(processor.cached_mod_make_inverse(y_2.p()), Status::Interrupted) {
                    return 1;
                }
            }
        } else if y_2.len() >= 2 && y_2.len() <= Processor::MAX_CACHED_MOD_DIVISOR_SIZE {
            heap.set_next_cached_bigint_divisor_bigint(y);
            processor.reset_divisor_count();
        }
    }
    let mut x_2 = x.digits();
    let mut y_2 = y.digits();
    let mut z = result.rw_digits();
    let pair { first: success, second: top_digit } = modulo_small(z.p(), x_2.p(), y_2.p());
    if success {
        MutableBigInt::canonicalize_with_length(result, z.len(), top_digit);
        return 0;
    }
    let status = isolate.bigint_processor().modulo_large(z.p(), x_2.p(), y_2.p());
    if matches!(status, Status::Interrupted) {
        return 1;
    }
    MutableBigInt::canonicalize_with_length(result, z.len(), z.msd());
    0
}

/// If we didn't have a cache hit, see if it's time to cache the current
/// divisor now. Only cache divisors that we see a lot.
pub const CACHING_THRESHOLD: i32 = 100;

pub unsafe fn mutable_bigint_bitwise_and_pos_pos_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    bitwise_and_pos_pos(result.rw_digits(), x.digits(), y.digits());
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_and_neg_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    bitwise_and_neg_neg(result.rw_digits(), x.digits(), y.digits());
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_and_pos_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    bitwise_and_pos_neg(result.rw_digits(), x.digits(), y.digits());
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_or_pos_pos_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    bitwise_or_pos_pos(result.rw_digits(), x.digits(), y.digits());
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_or_neg_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    bitwise_or_neg_neg(result.rw_digits(), x.digits(), y.digits());
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_or_pos_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    bitwise_or_pos_neg(result.rw_digits(), x.digits(), y.digits());
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_xor_pos_pos_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    bitwise_xor_pos_pos(result.rw_digits(), x.digits(), y.digits());
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_xor_neg_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    bitwise_xor_neg_neg(result.rw_digits(), x.digits(), y.digits());
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_xor_pos_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let y = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(y_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    bitwise_xor_pos_neg(result.rw_digits(), x.digits(), y.digits());
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_left_shift_and_canonicalize(result_addr: usize, x_addr: usize, shift: isize) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    left_shift(result.rw_digits(), x.digits(), shift as usize);
    MutableBigInt::canonicalize(result);
}

pub unsafe fn right_shift_result_length(x_addr: usize, x_sign: u32, shift: isize) -> u32 {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let mut state = RightShiftState::new();
    let length = bigint::right_shift_result_length(x.digits(), x_sign != 0, shift as usize, state.p());
    // Must match the same-named constant in builtins-bigint.tq!
    // TODO(jkummerow): Make this more robust.
    // {length} should be non-negative and fit in 30 bits.
    rt::dcheck!(length >> MUST_ROUND_DOWN_BIT_SHIFT == 0);
    ((state.must_round_down as u32) << MUST_ROUND_DOWN_BIT_SHIFT) | length
}

/// Must match the same-named constant in builtins-bigint.tq!
/// TODO(jkummerow): Make this more robust.
pub const MUST_ROUND_DOWN_BIT_SHIFT: u32 = 30;

pub unsafe fn mutable_bigint_right_shift_and_canonicalize(
    result_addr: usize,
    x_addr: usize,
    shift: isize,
    must_round_down: u32,
) {
    let x = cast::<BigInt, Object, _, Tagged<BigInt>>(TaggedObject::with_usize(x_addr));
    let result = cast::<MutableBigInt, Object, _, Tagged<MutableBigInt>>(TaggedObject::with_usize(result_addr));
    let state = RightShiftState { must_round_down: must_round_down == 1 };
    right_shift(result.rw_digits(), x.digits(), shift as usize, state.p());
    MutableBigInt::canonicalize(result);
}
