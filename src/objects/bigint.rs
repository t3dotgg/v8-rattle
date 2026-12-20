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

use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just};
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::utility::pair;
use crate::src::ast::modules;
use crate::src::ast::ast_value_factory::Factory;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_1, BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_8, BitField,
};
use crate::src::base::hashing::{hash32, hash64};
use crate::src::base::logging::{fatal_no_security_impact, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::Double;
use crate::src::base::strong_alias::ClearRecordedSlots;
use crate::src::base::vector::ConstVector;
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
use crate::src::copies::include::v8_maybe::{nothing_bool, nothing_comparison_result};
use crate::src::copies::lib::math::abs;
use crate::src::execution::isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory;
use crate::src::heap::factory_base::{AllocateRawWithImmortalMap, FactoryBase, Isolate, ReadOnlyRoots};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::numbers::conversions::{BigintProcessor, double_to_integer, string_to_bigint};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_bigint, is_js_receiver, is_string};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{ComparisonResult, Object};
use crate::src::objects::oddball::is_boolean;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::UnalignedValueMember;
use crate::src::objects::union::Number;
use crate::src::sandbox::check::sbxcheck;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBase {
    pub base: PrimitiveHeapObject,
    pub bitfield: atomic<u32, AtomicBaseTrue<u32>>,
    pub flexible_array_member_data: [UnalignedValueMember<usize, 8>; 0],
}
// kMaxLength definition assumes this:
const _: () = assert!(BigIntBase::DIGIT_SIZE == SYSTEM_POINTER_SIZE as u32);

impl BigIntBase {
    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 {
        BitField::<u32, 8, 24, u32>::decode::<{ BIT_FIELD_MASK_8 }, { BIT_FIELD_SHIFT_8 }>(__atomic_base::<
            u32,
            __cxx_atomic_base_impl<u32>,
        >::load(
            &raw const (*this).bitfield.base.base,
            MEMORY_ORDER_RELAXED,
        ))
    }

    /// For use by the GC.
    #[inline]
    pub unsafe fn length_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> u32 {
        BitField::<u32, 8, 24, u32>::decode::<{ BIT_FIELD_MASK_8 }, { BIT_FIELD_SHIFT_8 }>(__atomic_base::<
            u32,
            __cxx_atomic_base_impl<u32>,
        >::load(
            &raw const (*this).bitfield.base.base,
            MEMORY_ORDER_ACQUIRE,
        ))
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
    pub unsafe fn sign(this: *const Self) -> bool {
        <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(__atomic_base::<
            u32,
            __cxx_atomic_base_impl<u32>,
        >::load(
            &raw const (*this).bitfield.base.base,
            MEMORY_ORDER_RELAXED,
        ))
    }

    #[inline]
    pub unsafe fn digit(this: *const Self, n: u32) -> usize {
        UnalignedValueMember::<usize, 8>::value(
            (Self::raw_digits(this) as *const UnalignedValueMember<usize, 8>).offset(n as isize),
        )
    }

    #[inline]
    pub unsafe fn is_zero(this: *const Self) -> bool { Self::length(this) == 0 }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(BigInt, base.flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn raw_digits(this: *const Self) -> *const [UnalignedValueMember<usize, 8>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn raw_digits_mut(this: *mut Self) -> *mut [UnalignedValueMember<usize, 8>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreshlyAllocatedBigInt {
    pub base: BigIntBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt {
    pub base: BigIntBase,
}

impl BigInt {
    #[inline]
    pub unsafe fn to_boolean(this: *mut Self) -> bool { !BigIntBase::is_zero(this as *const BigIntBase) }

    #[inline]
    pub unsafe fn hash(this: *mut Self) -> u32 {
        hash32(
            BigIntBase::length(this as *const BigIntBase)
                | if BigIntBase::sign(this as *const BigIntBase) { 1i32 << 30 } else { 0i32 } as u32,
        ) ^ hash64(if BigIntBase::is_zero(this as *const BigIntBase) {
            0
        } else {
            BigIntBase::digit(this as *const BigIntBase, 0)
        }) as u32
    }

    #[inline]
    pub unsafe fn is_negative(this: *const Self) -> bool { BigIntBase::sign(this as *const BigIntBase) }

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

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MutableBigIntRounding {
    RoundDown,
    Tie,
    RoundUp,
}

impl MutableBigInt {
    #[inline]
    pub unsafe fn zero<IsolateT: Copy, T: Copy>(isolate: *mut IsolateT, allocation: AllocationType) -> Handle<BigInt>
    where
        *mut IsolateT: ThrowBigintTooBig<Self>,
        FactoryBase<T>: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<IsolateT>,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        IsolateT: Factory<T>,
    {
        // TODO(jkummerow): Consider caching a canonical zero-BigInt.
        Self::make_immutable_handle(Self::make::<IsolateT, T>(isolate, 0, allocation).to_handle_checked())
    }

    /// Allocation helpers.
    pub unsafe fn make<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<Self>
    where
        *mut IsolateT: ThrowBigintTooBig<Self>,
        FactoryBase<T>: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<IsolateT>,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        IsolateT: Factory<T>,
    {
        if length > BigIntBase::MAX_LENGTH {
            return <*mut IsolateT as ThrowBigintTooBig<Self>>::throw_bigint_too_big(isolate);
        }
        let result = cast::<Handle<FreshlyAllocatedBigInt>, Handle<Self>, Self, FreshlyAllocatedBigInt>(
            FactoryBase::<T>::new_bigint::<IsolateT>(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                length,
                allocation,
            ),
        );
        Self::initialize_bitfield(result.arrow().arrow(), false, length);
        MaybeHandle::from_handle::<Self>(result)
    }

    pub unsafe fn make_immutable_handle(result: Handle<Self>) -> Handle<BigInt> {
        Self::canonicalize(result.deref());
        cast::<Handle<Self>, Handle<BigInt>, BigInt, Self>(result)
    }

    #[inline]
    pub unsafe fn digit_ismax(x: usize) -> bool { !x == 0 }

    #[inline]
    pub unsafe fn set_sign(this: *mut Self, new_sign: bool) {
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::store(
            &raw mut (*this).base.base.bitfield.base.base,
            <BitField<bool, 0, 1>>::update::<{ <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0>(
                __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
                    &raw const (*this).base.base.bitfield.base.base,
                    MEMORY_ORDER_RELAXED,
                ),
                new_sign,
            ),
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, new_length: u32, p2: ReleaseStoreTag) {
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::store(
            &raw mut (*this).base.base.bitfield.base.base,
            BitField::<u32, 8, 24, u32>::update_u32::<
                { BIT_FIELD_MASK_8 },
                { BitField::<u32, 8, 24, u32>::MAX },
                { BIT_FIELD_SHIFT_8 },
            >(
                __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
                    &raw const (*this).base.base.bitfield.base.base,
                    MEMORY_ORDER_RELAXED,
                ),
                new_length,
            ),
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn initialize_bitfield(this: *mut Self, sign: bool, length: u32) {
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::store(
            &raw mut (*this).base.base.bitfield.base.base,
            BitField::<u32, 8, 24, u32>::encode::<{ BitField::<u32, 8, 24, u32>::MAX }, { BIT_FIELD_SHIFT_8 }>(length)
                | <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(sign),
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn set_digit(this: *mut Self, n: u32, value: usize) {
        UnalignedValueMember::<usize, 8>::set_value(
            (BigIntBase::raw_digits_mut(&raw mut (*this).base.base) as *mut UnalignedValueMember<usize, 8>)
                .offset(n as isize),
            value,
        );
    }
}

impl BigIntBase {
    pub unsafe fn digits(this: *const Self) -> Digits {
        Digits::with_mem(Self::raw_digits(this) as *const usize, Self::length(this))
    }
}

impl MutableBigInt {
    pub unsafe fn rw_digits(this: *mut Self) -> RWDigits {
        RWDigits::new(
            BigIntBase::raw_digits_mut(&raw mut (*this).base.base) as *mut usize,
            BigIntBase::length(&raw const (*this).base.base),
        )
    }
}

pub unsafe fn throw_bigint_too_big<T: Copy>(isolate: *mut isolate::Isolate) -> MaybeHandle<T> {
    // If the result of a BigInt computation is truncated to 64 bit, Turbofan
    // can sometimes truncate intermediate results already, which can prevent
    // those from exceeding the maximum length, effectively preventing a
    // range_error from being thrown. As this is a performance optimization, this
    // behavior is accepted. To prevent the correctness fuzzer from detecting this
    // difference, we crash the program.
    if V8_FLAGS.correctness_fuzzer_suppressions.to_bool() {
        fatal_no_security_impact(c"Aborting on invalid BigInt length".as_ptr(), rt::va!());
    }
    isolate::Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            factory::Factory::new_range_error(isolate::Isolate::factory(isolate), MessageTemplate::BigIntTooBig)
                .deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
}

pub unsafe fn throw_bigint_too_big_mutable_bigint(isolate: *mut LocalIsolate) -> MaybeHandle<MutableBigInt> {
    // If the result of a BigInt computation is truncated to 64 bit, Turbofan
    // can sometimes truncate intermediate results already, which can prevent
    // those from exceeding the maximum length, effectively preventing a
    // range_error from being thrown. As this is a performance optimization, this
    // behavior is accepted. To prevent the correctness fuzzer from detecting this
    // difference, we crash the program.
    if V8_FLAGS.correctness_fuzzer_suppressions.to_bool() {
        fatal_no_security_impact(c"Aborting on invalid BigInt length".as_ptr(), rt::va!());
    }
    LocalIsolate::throw(
        isolate,
        LocalFactory::new_range_error(LocalIsolate::factory(isolate), MessageTemplate::BigIntTooBig).deref_object(),
    );
    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
}

impl<T: Copy> ThrowBigintTooBig<T> for *mut isolate::Isolate {
    #[inline(always)]
    unsafe fn throw_bigint_too_big(isolate: Self) -> MaybeHandle<T> { throw_bigint_too_big::<T>(isolate) }
}

rt::forward!(*mut LocalIsolate as ThrowBigintTooBig<MutableBigInt>: throw_bigint_too_big(isolate: Self) -> MaybeHandle<MutableBigInt> = throw_bigint_too_big_mutable_bigint);

pub trait ThrowBigintTooBig<T>: Sized {
    unsafe fn throw_bigint_too_big(isolate: Self) -> MaybeHandle<T>;
}

impl MutableBigInt {
    pub unsafe fn new_from_int(isolate: *mut isolate::Isolate, value: i32) -> Handle<BigInt> {
        if value == 0 {
            return Self::zero::<isolate::Isolate, factory::Factory>(isolate, AllocationType::Young);
        }
        let result = cast::<Handle<FreshlyAllocatedBigInt>, Handle<Self>, Self, FreshlyAllocatedBigInt>(FactoryBase::<
            factory::Factory,
        >::new_bigint::<
            isolate::Isolate,
        >(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            1,
            AllocationType::Young,
        ));
        let sign = value < 0;
        Self::initialize_bitfield(result.arrow().arrow(), sign, 1);
        if !sign {
            Self::set_digit(result.arrow().arrow(), 0, value as usize);
        } else if value == MIN_INT {
            const { assert!(MIN_INT == i32::MIN) };
            Self::set_digit(result.arrow().arrow(), 0, MAX_INT as usize + 1);
        } else {
            Self::set_digit(result.arrow().arrow(), 0, -value as usize);
        }
        Self::make_immutable_handle(result)
    }

    pub unsafe fn new_from_double(isolate: *mut isolate::Isolate, value: f64) -> Handle<BigInt> {
        if value == 0.0 {
            return Self::zero::<isolate::Isolate, factory::Factory>(isolate, AllocationType::Young);
        }
        let sign = value < 0.0; // -0 was already handled above.
        let double_bits = bit_cast::<f64, usize>(&raw const value);
        let raw_exponent = (double_bits >> Double::PHYSICAL_SIGNIFICAND_SIZE) as i32 & 0x7FF;
        let exponent = (raw_exponent - 0x3FF) as u32;
        let digits = exponent / BigIntBase::DIGIT_BITS + 1;
        let result = cast::<Handle<FreshlyAllocatedBigInt>, Handle<Self>, Self, FreshlyAllocatedBigInt>(FactoryBase::<
            factory::Factory,
        >::new_bigint::<
            isolate::Isolate,
        >(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            digits,
            AllocationType::Young,
        ));
        Self::initialize_bitfield(result.arrow().arrow(), sign, digits);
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
            digit = mantissa << (msd_topbit - mantissa_top_bit);
            mantissa = 0;
        }
        Self::set_digit(result.arrow().arrow(), digits - 1, digit);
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
                    digit = mantissa;
                    mantissa = 0;
                }
            } else {
                digit = 0;
            }
            Self::set_digit(result.arrow().arrow(), digit_index as u32, digit);
            digit_index -= 1;
        }
        Self::make_immutable_handle(result)
    }

    pub unsafe fn copy(isolate: *mut isolate::Isolate, source: DirectHandle<BigIntBase>) -> Handle<Self> {
        let length = BigIntBase::length(source.arrow().arrow().arrow());
        // Allocating a BigInt of the same length as an existing BigInt cannot throw.
        let result = Self::make::<isolate::Isolate, factory::Factory>(isolate, length, AllocationType::Young)
            .to_handle_checked();
        rt::memcpy(
            BigIntBase::raw_digits_mut(result.arrow().arrow() as *mut BigIntBase) as *mut rt::c_void,
            BigIntBase::raw_digits_mut(source.arrow().arrow().arrow()) as *const rt::c_void,
            length.wrapping_mul(BigIntBase::DIGIT_SIZE) as usize,
        );
        result
    }

    pub unsafe fn initialize_digits(this: *mut Self, length: u32, value: u8) {
        rt::memset(
            BigIntBase::raw_digits_mut(&raw mut (*this).base.base) as *mut rt::c_void,
            value as i32,
            length.wrapping_mul(BigIntBase::DIGIT_SIZE) as usize,
        );
    }

    /// Bottleneck for converting MutableBigInts to BigInts.
    pub unsafe fn make_immutable(maybe: MaybeHandle<Self>) -> MaybeHandle<BigInt> {
        let mut result = Handle::<Self>::new();
        if !maybe.to_handle(&raw mut result) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle::<BigInt>(Self::make_immutable_handle(result))
    }

    pub unsafe fn make_immutable_handle_with_length(
        result: Handle<Self>,
        length: u32,
        top_digit: usize,
    ) -> Handle<BigInt> {
        if top_digit == 0 {
            Self::canonicalize_slow(result.deref(), length);
        }
        cast::<Handle<Self>, Handle<BigInt>, BigInt, Self>(result)
    }

    #[inline(never)]
    pub unsafe fn canonicalize_slow(result: Tagged<Self>, old_length: u32) {
        let mut new_length = old_length;
        if new_length > 0 {
            new_length = new_length.wrapping_sub(1);
            while new_length > 0 && BigIntBase::digit(result.arrow() as *const BigIntBase, new_length - 1) == 0 {
                new_length -= 1;
            }
        }
        let to_trim = old_length.wrapping_sub(new_length);
        if to_trim != 0 {
            let heap = isolate::Isolate::heap_mut(isolate::Isolate::Current());
            if !HeapLayout::in_any_large_space(result.base) {
                let old_size = BigInt::size_for(old_length);
                let new_size = BigInt::size_for(new_length);
                Heap::notify_object_size_change(
                    heap,
                    result.base,
                    old_size as i32,
                    new_size as i32,
                    ClearRecordedSlots::new(false),
                );
            }
            Self::set_length(result.arrow(), new_length, RELEASE_STORE);
            // Canonicalize -0n.
            if new_length == 0 {
                Self::set_sign(result.arrow(), false);
                // TODO(jkummerow): If we cache a canonical 0n, return that here.
            }
        }
        // Callers that don't require trimming must ensure this themselves.
    }

    #[inline(always)]
    pub unsafe fn canonicalize(result: Tagged<Self>) {
        // Check if we need to right-trim any leading zero-digits.
        let old_length = BigIntBase::length(result.arrow() as *const BigIntBase);
        if old_length > 0 && BigIntBase::digit(result.arrow() as *const BigIntBase, old_length - 1) != 0 {
            return;
        }
        Self::canonicalize_slow(result, old_length);
    }

    #[inline(always)]
    pub unsafe fn canonicalize_with_length(result: Tagged<Self>, length: u32, top_digit: usize) {
        if top_digit != 0 {
            return;
        }
        Self::canonicalize_slow(result, length);
    }
}

impl BigInt {
    /// Special functions for StringToBigIntHelper:
    pub unsafe fn zero<IsolateT: Copy, T: Copy>(isolate: *mut IsolateT, allocation: AllocationType) -> Handle<Self>
    where
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt>,
        FactoryBase<T>: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<IsolateT>,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        IsolateT: Factory<T>,
    {
        MutableBigInt::zero::<IsolateT, T>(isolate, allocation)
    }

    pub unsafe fn allocate<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        accumulator: *mut FromStringAccumulator,
        negative: bool,
        allocation: AllocationType,
    ) -> MaybeHandle<Self>
    where
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        FactoryBase<T>: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<IsolateT>,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        IsolateT: Factory<T> + BigintProcessor,
    {
        let digits = FromStringAccumulator::result_length(accumulator);
        let result = MutableBigInt::make::<IsolateT, T>(isolate, digits, allocation).to_handle_checked();
        let status = Processor::from_string(
            <IsolateT as BigintProcessor>::bigint_processor(isolate),
            MutableBigInt::rw_digits(result.arrow().arrow()),
            accumulator,
        );
        if matches!(status, Status::Interrupted) {
            <*mut IsolateT as Terminate>::terminate(isolate);
            return MaybeHandle::new();
        }
        if digits > 0 {
            MutableBigInt::set_sign(result.arrow().arrow(), negative);
        }
        MaybeHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn from_int64<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        n: isize,
        allocation: AllocationType,
    ) -> Handle<Self>
    where
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt>,
        FactoryBase<T>: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<IsolateT>,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        IsolateT: Factory<T>,
    {
        if n == 0 {
            return MutableBigInt::zero::<IsolateT, T>(isolate, allocation);
        }
        let length: u32 = 64 / BigIntBase::DIGIT_BITS;
        let result = cast::<Handle<FreshlyAllocatedBigInt>, Handle<MutableBigInt>, MutableBigInt, FreshlyAllocatedBigInt>(
            FactoryBase::<T>::new_bigint::<IsolateT>(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                length,
                allocation,
            ),
        );
        let sign = n < 0;
        MutableBigInt::initialize_bitfield(result.arrow().arrow(), sign, length);
        let absolute: usize = if !sign {
            n as usize
        } else if n == isize::MIN {
            isize::MAX as usize + 1
        } else {
            n.wrapping_neg() as usize
        };
        MutableBigInt::set_64_bits(result.arrow().arrow(), absolute);
        MutableBigInt::make_immutable_handle(result)
    }

    pub unsafe fn from_uint64<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        n: usize,
        allocation: AllocationType,
    ) -> Handle<Self>
    where
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt>,
        FactoryBase<T>: AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<IsolateT>,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        IsolateT: Factory<T>,
    {
        if n == 0 {
            return MutableBigInt::zero::<IsolateT, T>(isolate, allocation);
        }
        let length: u32 = 64 / BigIntBase::DIGIT_BITS;
        let result = cast::<Handle<FreshlyAllocatedBigInt>, Handle<MutableBigInt>, MutableBigInt, FreshlyAllocatedBigInt>(
            FactoryBase::<T>::new_bigint::<IsolateT>(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                length,
                allocation,
            ),
        );
        MutableBigInt::initialize_bitfield(result.arrow().arrow(), false, length);
        MutableBigInt::set_64_bits(result.arrow().arrow(), n);
        MutableBigInt::make_immutable_handle(result)
    }

    /// Implementation of the Spec methods, see:
    /// https://tc39.es/proposal-bigint/#sec-numeric-types
    /// Sections 1.1.1 through 1.1.19.
    pub unsafe fn unary_minus(isolate: *mut isolate::Isolate, x: DirectHandle<Self>) -> Handle<Self> {
        // Special case: There is no -0n.
        if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) {
            return indirect_handle_with_isolate::<Self>(x, isolate);
        }
        let result = MutableBigInt::copy(isolate, DirectHandle::<BigIntBase>::from_direct_handle_bigint(x));
        MutableBigInt::set_sign(
            result.arrow().arrow(),
            !BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase),
        );
        MutableBigInt::make_immutable_handle(result)
    }

    pub unsafe fn bitwise_not(isolate: *mut isolate::Isolate, x: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        let result: MaybeHandle<MutableBigInt> = if BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase) {
            // ~(-x) == ~(~(x-1)) == x-1
            MaybeHandle::<MutableBigInt>::from_handle::<MutableBigInt>(MutableBigInt::absolute_sub_one(
                isolate,
                DirectHandle::<BigIntBase>::from_direct_handle_bigint(x),
            ))
        } else {
            // ~x == -x-1 == -(x+1)
            MutableBigInt::absolute_add_one(
                isolate,
                DirectHandle::<BigIntBase>::from_direct_handle_bigint(x),
                true,
                <Tagged<MutableBigInt>>::new(),
            )
        };
        MaybeDirectHandle::from_maybe_handle(MutableBigInt::make_immutable(result))
    }

    pub unsafe fn exponentiate(
        isolate: *mut isolate::Isolate,
        base: DirectHandle<Self>,
        exponent: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If exponent is < 0, throw a RangeError exception.
        if BigIntBase::sign(exponent.arrow().arrow().arrow() as *const BigIntBase) {
            isolate::Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_range_error_with_args_string(
                        isolate::Isolate::factory(isolate),
                        MessageTemplate::MustBePositive,
                        factory::Factory::new_string_from_static_chars::<9>(
                            isolate::Isolate::factory(isolate),
                            rt::literal(b"Exponent\0"),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 2. If base is 0n and exponent is 0n, return 1n.
        if BigIntBase::is_zero(exponent.arrow().arrow().arrow() as *const BigIntBase) {
            return MaybeDirectHandle::from_handle::<Self>(MutableBigInt::new_from_int(isolate, 1));
        }
        // 3. Return a BigInt representing the mathematical value of base raised
        //    to the power exponent.
        if BigIntBase::is_zero(base.arrow().arrow().arrow() as *const BigIntBase) {
            return MaybeDirectHandle::from_direct_handle(base);
        }
        if BigIntBase::length(base.arrow().arrow().arrow() as *const BigIntBase) == 1
            && BigIntBase::digit(base.arrow().arrow().arrow() as *const BigIntBase, 0) == 1
        {
            // (-1) ** even_number == 1.
            if BigIntBase::sign(base.arrow().arrow().arrow() as *const BigIntBase)
                && (BigIntBase::digit(exponent.arrow().arrow().arrow() as *const BigIntBase, 0) & 1) == 0
            {
                return MaybeDirectHandle::from_handle::<Self>(Self::unary_minus(isolate, base));
            }
            // (-1) ** odd_number == -1; 1 ** anything == 1.
            return MaybeDirectHandle::from_direct_handle(base);
        }
        // For all bases >= 2, very large exponents would lead to unrepresentable
        // results.
        const { assert!((BigIntBase::MAX_BITS as usize) < usize::MAX) };
        if BigIntBase::length(exponent.arrow().arrow().arrow() as *const BigIntBase) > 1 {
            return MaybeDirectHandle::from_maybe_handle(throw_bigint_too_big::<Self>(isolate));
        }
        let exp_value = BigIntBase::digit(exponent.arrow().arrow().arrow() as *const BigIntBase, 0);
        if exp_value == 1 {
            return MaybeDirectHandle::from_direct_handle(base);
        }
        if exp_value >= BigIntBase::MAX_BITS as usize {
            return MaybeDirectHandle::from_maybe_handle(throw_bigint_too_big::<Self>(isolate));
        }
        const { assert!(BigIntBase::MAX_BITS <= MAX_UINT32) };
        let mut n = exp_value as u32;
        if BigIntBase::length(base.arrow().arrow().arrow() as *const BigIntBase) == 1
            && BigIntBase::digit(base.arrow().arrow().arrow() as *const BigIntBase, 0) == 2
        {
            // Fast path for 2^n.
            let needed_digits: u32 = 1 + n / BigIntBase::DIGIT_BITS;
            let mut result = Handle::<MutableBigInt>::new();
            if !MutableBigInt::make::<isolate::Isolate, factory::Factory>(isolate, needed_digits, AllocationType::Young)
                .to_handle(&raw mut result)
            {
                return MaybeDirectHandle::new();
            }
            MutableBigInt::initialize_digits(result.arrow().arrow(), needed_digits, 0);
            // All bits are zero. Now set the n-th bit.
            let msd: usize = 1 << (n % BigIntBase::DIGIT_BITS);
            MutableBigInt::set_digit(result.arrow().arrow(), needed_digits - 1, msd);
            // Result is negative for odd powers of -2n.
            if BigIntBase::sign(base.arrow().arrow().arrow() as *const BigIntBase) {
                MutableBigInt::set_sign(result.arrow().arrow(), (n & 1) != 0);
            }
            return MaybeDirectHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle(result));
        }
        let mut result = DirectHandle::<Self>::new();
        let mut running_square = base;
        // This implicitly sets the result's sign correctly.
        if (n & 1) != 0 {
            result = base;
        }
        n >>= 1;
        while n != 0 {
            let mut maybe_result =
                MaybeDirectHandle::<Self>::from_maybe_handle(Self::multiply(isolate, running_square, running_square));
            if !maybe_result.to_handle(&raw mut running_square) {
                return maybe_result;
            }
            if (n & 1) != 0 {
                if result.is_null() {
                    result = running_square;
                } else {
                    maybe_result =
                        MaybeDirectHandle::<Self>::from_maybe_handle(Self::multiply(isolate, result, running_square));
                    if !maybe_result.to_handle(&raw mut result) {
                        return maybe_result;
                    }
                }
            }
            n >>= 1;
        }
        MaybeDirectHandle::from_direct_handle(result)
    }

    pub unsafe fn multiply(
        isolate: *mut isolate::Isolate,
        x: DirectHandle<Self>,
        y: DirectHandle<Self>,
    ) -> MaybeHandle<Self> {
        if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) {
            return MaybeHandle::from_handle::<Self>(indirect_handle_with_isolate::<Self>(x, isolate));
        }
        if BigIntBase::is_zero(y.arrow().arrow().arrow() as *const BigIntBase) {
            return MaybeHandle::from_handle::<Self>(indirect_handle_with_isolate::<Self>(y, isolate));
        }
        let result_length = multiply_result_length(
            BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
            BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase),
        );
        let mut result = Handle::<MutableBigInt>::new();
        if !MutableBigInt::make::<isolate::Isolate, factory::Factory>(isolate, result_length, AllocationType::Young)
            .to_handle(&raw mut result)
        {
            return MaybeHandle::new();
        }
        let mut x_2 = BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase);
        let mut y_2 = BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase);
        let mut z = MutableBigInt::rw_digits(result.arrow().arrow());
        let result_sign = BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase)
            != BigIntBase::sign(y.arrow().arrow().arrow() as *const BigIntBase);
        let pair { first: success, second: top_digit } = multiply_small(&raw mut z, &raw mut x_2, &raw mut y_2);
        if success {
            MutableBigInt::set_sign(result.arrow().arrow(), result_sign);
            return MaybeHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle_with_length(
                result,
                Digits::len(&raw mut z.base),
                top_digit,
            ));
        }
        let status = Processor::multiply_large(
            isolate::Isolate::bigint_processor(isolate),
            &raw mut z,
            &raw mut x_2,
            &raw mut y_2,
        );
        if matches!(status, Status::Interrupted) {
            isolate::Isolate::terminate_execution(isolate);
            return MaybeHandle::new();
        }
        MutableBigInt::set_sign(result.arrow().arrow(), result_sign);
        MaybeHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn divide(
        isolate: *mut isolate::Isolate,
        x: DirectHandle<Self>,
        y: DirectHandle<Self>,
    ) -> MaybeHandle<Self> {
        // 1. If y is 0n, throw a RangeError exception.
        if BigIntBase::is_zero(y.arrow().arrow().arrow() as *const BigIntBase) {
            isolate::Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_range_error(
                        isolate::Isolate::factory(isolate),
                        MessageTemplate::BigIntDivZero,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 2. Let quotient be the mathematical value of x divided by y.
        // 3. Return a BigInt representing quotient rounded towards 0 to the next
        //    integral value.
        if compare(
            BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
            BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase),
        ) < 0
        {
            return MaybeHandle::from_handle::<Self>(Self::zero::<isolate::Isolate, factory::Factory>(
                isolate,
                AllocationType::Young,
            ));
        }
        let result_sign = BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase)
            != BigIntBase::sign(y.arrow().arrow().arrow() as *const BigIntBase);
        if BigIntBase::length(y.arrow().arrow().arrow() as *const BigIntBase) == 1
            && BigIntBase::digit(y.arrow().arrow().arrow() as *const BigIntBase, 0) == 1
        {
            return MaybeHandle::from_handle::<Self>(
                if result_sign == BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase) {
                    indirect_handle_with_isolate::<Self>(x, isolate)
                } else {
                    Self::unary_minus(isolate, x)
                },
            );
        }
        let mut quotient = Handle::<MutableBigInt>::new();
        let result_length = divide_result_length(
            BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
            BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase),
        );
        if !MutableBigInt::make::<isolate::Isolate, factory::Factory>(isolate, result_length, AllocationType::Young)
            .to_handle(&raw mut quotient)
        {
            return MaybeHandle::new();
        }
        let mut x_2 = BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase);
        let mut y_2 = BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase);
        let mut z = MutableBigInt::rw_digits(quotient.arrow().arrow());
        let pair { first: success, second: top_digit } = divide_small(&raw mut z, x_2, &raw mut y_2);
        if success {
            MutableBigInt::set_sign(quotient.arrow().arrow(), result_sign);
            return MaybeHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle_with_length(
                quotient,
                Digits::len(&raw mut z.base),
                top_digit,
            ));
        }
        let status = Processor::divide_large(
            isolate::Isolate::bigint_processor(isolate),
            &raw mut z,
            &raw mut x_2,
            &raw mut y_2,
        );
        if matches!(status, Status::Interrupted) {
            isolate::Isolate::terminate_execution(isolate);
            return MaybeHandle::new();
        }
        MutableBigInt::set_sign(quotient.arrow().arrow(), result_sign);
        MaybeHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle(quotient))
    }

    pub unsafe fn remainder(
        isolate: *mut isolate::Isolate,
        x: DirectHandle<Self>,
        y: DirectHandle<Self>,
    ) -> MaybeHandle<Self> {
        // 1. If y is 0n, throw a RangeError exception.
        if BigIntBase::is_zero(y.arrow().arrow().arrow() as *const BigIntBase) {
            isolate::Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_range_error(
                        isolate::Isolate::factory(isolate),
                        MessageTemplate::BigIntDivZero,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 2. Return the BigInt representing x modulo y.
        // See https://github.com/tc39/proposal-bigint/issues/84 though.
        if compare(
            BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
            BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase),
        ) < 0
        {
            return MaybeHandle::from_handle::<Self>(indirect_handle_with_isolate::<Self>(x, isolate));
        }
        if BigIntBase::length(y.arrow().arrow().arrow() as *const BigIntBase) == 1
            && BigIntBase::digit(y.arrow().arrow().arrow() as *const BigIntBase, 0) == 1
        {
            return MaybeHandle::from_handle::<Self>(Self::zero::<isolate::Isolate, factory::Factory>(
                isolate,
                AllocationType::Young,
            ));
        }
        let mut remainder = Handle::<MutableBigInt>::new();
        let result_length = modulo_result_length(BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase));
        if !MutableBigInt::make::<isolate::Isolate, factory::Factory>(isolate, result_length, AllocationType::Young)
            .to_handle(&raw mut remainder)
        {
            return MaybeHandle::new();
        }
        let mut x_2 = BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase);
        let mut y_2 = BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase);
        let mut z = MutableBigInt::rw_digits(remainder.arrow().arrow());
        let pair { first: success, second: top_digit } = modulo_small(&raw mut z, &raw mut x_2, &raw mut y_2);
        if success {
            MutableBigInt::set_sign(
                remainder.arrow().arrow(),
                BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase),
            );
            return MaybeHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle_with_length(
                remainder,
                Digits::len(&raw mut z.base),
                top_digit,
            ));
        }
        let status = Processor::modulo_large(
            isolate::Isolate::bigint_processor(isolate),
            &raw mut z,
            &raw mut x_2,
            &raw mut y_2,
        );
        if matches!(status, Status::Interrupted) {
            isolate::Isolate::terminate_execution(isolate);
            return MaybeHandle::new();
        }
        MutableBigInt::set_sign(
            remainder.arrow().arrow(),
            BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase),
        );
        MaybeHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle(remainder))
    }

    pub unsafe fn add(
        isolate: *mut isolate::Isolate,
        x: DirectHandle<Self>,
        y: DirectHandle<Self>,
    ) -> MaybeHandle<Self> {
        if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) {
            return MaybeHandle::from_handle::<Self>(indirect_handle_with_isolate::<Self>(y, isolate));
        }
        if BigIntBase::is_zero(y.arrow().arrow().arrow() as *const BigIntBase) {
            return MaybeHandle::from_handle::<Self>(indirect_handle_with_isolate::<Self>(x, isolate));
        }
        let xsign = BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase);
        let ysign = BigIntBase::sign(y.arrow().arrow().arrow() as *const BigIntBase);
        let result_length = add_signed_result_length(
            BigIntBase::length(x.arrow().arrow().arrow() as *const BigIntBase),
            BigIntBase::length(y.arrow().arrow().arrow() as *const BigIntBase),
            xsign == ysign,
        );
        let mut result = Handle::<MutableBigInt>::new();
        if !MutableBigInt::make::<isolate::Isolate, factory::Factory>(isolate, result_length, AllocationType::Young)
            .to_handle(&raw mut result)
        {
            // Allocation fails when {result_length} exceeds the max BigInt size.
            return MaybeHandle::new();
        }
        let result_sign = add_signed(
            MutableBigInt::rw_digits(result.arrow().arrow()),
            BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
            xsign,
            BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase),
            ysign,
        );
        MutableBigInt::set_sign(result.arrow().arrow(), result_sign);
        MaybeHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn subtract(
        isolate: *mut isolate::Isolate,
        x: DirectHandle<Self>,
        y: DirectHandle<Self>,
    ) -> MaybeHandle<Self> {
        if BigIntBase::is_zero(y.arrow().arrow().arrow() as *const BigIntBase) {
            return MaybeHandle::from_handle::<Self>(indirect_handle_with_isolate::<Self>(x, isolate));
        }
        if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) {
            return MaybeHandle::from_handle::<Self>(Self::unary_minus(isolate, y));
        }
        let xsign = BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase);
        let ysign = BigIntBase::sign(y.arrow().arrow().arrow() as *const BigIntBase);
        let result_length = subtract_signed_result_length(
            BigIntBase::length(x.arrow().arrow().arrow() as *const BigIntBase),
            BigIntBase::length(y.arrow().arrow().arrow() as *const BigIntBase),
            xsign == ysign,
        );
        let mut result = Handle::<MutableBigInt>::new();
        if !MutableBigInt::make::<isolate::Isolate, factory::Factory>(isolate, result_length, AllocationType::Young)
            .to_handle(&raw mut result)
        {
            // Allocation fails when {result_length} exceeds the max BigInt size.
            return MaybeHandle::new();
        }
        let result_sign = subtract_signed(
            MutableBigInt::rw_digits(result.arrow().arrow()),
            BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
            xsign,
            BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase),
            ysign,
        );
        MutableBigInt::set_sign(result.arrow().arrow(), result_sign);
        MaybeHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle(result))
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
        let x_sign = BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase);
        if x_sign != BigIntBase::sign(y.arrow().arrow().arrow() as *const BigIntBase) {
            return unequal_sign(x_sign);
        }
        let result = compare(
            BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
            BigIntBase::digits(y.arrow().arrow().arrow() as *const BigIntBase),
        );
        if result > 0 {
            return absolute_greater(x_sign);
        }
        if result < 0 {
            return absolute_less(x_sign);
        }
        ComparisonResult::Equal
    }

    pub unsafe fn equal_to_bigint(x: Tagged<Self>, y: Tagged<Self>) -> bool {
        if BigIntBase::sign(x.arrow() as *const BigIntBase) != BigIntBase::sign(y.arrow() as *const BigIntBase) {
            return false;
        }
        if BigIntBase::length(x.arrow() as *const BigIntBase) != BigIntBase::length(y.arrow() as *const BigIntBase) {
            return false;
        }
        let mut i: u32 = 0;
        while i < BigIntBase::length(x.arrow() as *const BigIntBase) {
            if BigIntBase::digit(x.arrow() as *const BigIntBase, i)
                != BigIntBase::digit(y.arrow() as *const BigIntBase, i)
            {
                return false;
            }
            i += 1;
        }
        true
    }

    /// Other parts of the public interface.
    pub unsafe fn increment(isolate: *mut isolate::Isolate, x: DirectHandle<Self>) -> MaybeHandle<Self> {
        if BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase) {
            let result =
                MutableBigInt::absolute_sub_one(isolate, DirectHandle::<BigIntBase>::from_direct_handle_bigint(x));
            MutableBigInt::set_sign(result.arrow().arrow(), true);
            MaybeHandle::<Self>::from_handle::<Self>(MutableBigInt::make_immutable_handle(result))
        } else {
            MutableBigInt::make_immutable(MutableBigInt::absolute_add_one(
                isolate,
                DirectHandle::<BigIntBase>::from_direct_handle_bigint(x),
                false,
                <Tagged<MutableBigInt>>::new(),
            ))
        }
    }

    pub unsafe fn decrement(isolate: *mut isolate::Isolate, x: DirectHandle<Self>) -> MaybeHandle<Self> {
        let result: MaybeHandle<MutableBigInt> = if BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase) {
            MutableBigInt::absolute_add_one(
                isolate,
                DirectHandle::<BigIntBase>::from_direct_handle_bigint(x),
                true,
                <Tagged<MutableBigInt>>::new(),
            )
        } else if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) {
            // TODO(jkummerow): Consider caching a canonical -1n BigInt.
            return MaybeHandle::<Self>::from_handle::<Self>(MutableBigInt::new_from_int(isolate, -1));
        } else {
            MaybeHandle::<MutableBigInt>::from_handle::<MutableBigInt>(MutableBigInt::absolute_sub_one(
                isolate,
                DirectHandle::<BigIntBase>::from_direct_handle_bigint(x),
            ))
        };
        MutableBigInt::make_immutable(result)
    }

    pub unsafe fn compare_to_string(
        isolate: *mut isolate::Isolate,
        x: DirectHandle<Self>,
        y: DirectHandle<String>,
    ) -> Maybe<ComparisonResult> {
        // a. Let ny be StringToBigInt(y);
        let maybe_ny = MaybeDirectHandle::<Self>::from_maybe_handle(string_to_bigint(isolate, y));
        // b. If ny is NaN, return undefined.
        let mut ny = DirectHandle::<Self>::new();
        if !maybe_ny.to_handle(&raw mut ny) {
            if isolate::Isolate::has_exception(isolate) {
                return nothing_comparison_result();
            } else {
                return just::<ComparisonResult>(ComparisonResult::Undefined);
            }
        }
        // c. Return BigInt::lessThan(x, ny).
        just::<ComparisonResult>(Self::compare_to_bigint(x, ny))
    }

    pub unsafe fn equal_to_string(
        isolate: *mut isolate::Isolate,
        x: DirectHandle<Self>,
        y: DirectHandle<String>,
    ) -> Maybe<bool> {
        // a. Let n be StringToBigInt(y).
        let maybe_n = MaybeDirectHandle::<Self>::from_maybe_handle(string_to_bigint(isolate, y));
        // b. If n is NaN, return false.
        let mut n = DirectHandle::<Self>::new();
        if !maybe_n.to_handle(&raw mut n) {
            if isolate::Isolate::has_exception(isolate) {
                return nothing_bool();
            } else {
                return just::<bool>(false);
            }
        }
        // c. Return the result of x == n.
        just::<bool>(Self::equal_to_bigint(x.deref(), n.deref()))
    }

    pub unsafe fn equal_to_number(x: DirectHandle<Self>, y: DirectHandle<Object>) -> bool {
        // a. If x or y are any of NaN, +∞, or -∞, return false.
        // b. If the mathematical value of x is equal to the mathematical value of y,
        //    return true, otherwise return false.
        if HeapObject::is_smi_object(y.deref_object()) {
            let value = Smi::to_int(y.deref_object());
            if value == 0 {
                return BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase);
            }
            // Any multi-digit BigInt is bigger than a Smi.
            return BigIntBase::length(x.arrow().arrow().arrow() as *const BigIntBase) == 1
                && BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase) == (value < 0)
                && BigIntBase::digit(x.arrow().arrow().arrow() as *const BigIntBase, 0)
                    == abs(value as isize) as usize;
        }
        let value = HeapNumber::value(
            cast::<DirectHandle<Object>, DirectHandle<HeapNumber>, HeapNumber, Object>(y).arrow().arrow().arrow(),
        );
        matches!(Self::compare_to_double(x, value), ComparisonResult::Equal)
    }

    pub unsafe fn compare_to_number(x: DirectHandle<Self>, y: DirectHandle<Object>) -> ComparisonResult {
        if HeapObject::is_smi_object(y.deref_object()) {
            let x_sign = BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase);
            let y_value = Smi::to_int(y.deref_object());
            let y_sign = y_value < 0;
            if x_sign != y_sign {
                return unequal_sign(x_sign);
            }
            if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) {
                return if y_value == 0 { ComparisonResult::Equal } else { ComparisonResult::LessThan };
            }
            // Any multi-digit BigInt is bigger than a Smi.
            if BigIntBase::length(x.arrow().arrow().arrow() as *const BigIntBase) > 1 {
                return absolute_greater(x_sign);
            }
            let abs_value = abs(y_value as isize) as usize;
            let x_digit = BigIntBase::digit(x.arrow().arrow().arrow() as *const BigIntBase, 0);
            if x_digit > abs_value {
                return absolute_greater(x_sign);
            }
            if x_digit < abs_value {
                return absolute_less(x_sign);
            }
            return ComparisonResult::Equal;
        }
        let value = HeapNumber::value(
            cast::<DirectHandle<Object>, DirectHandle<HeapNumber>, HeapNumber, Object>(y).arrow().arrow().arrow(),
        );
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
        let x_sign = BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase);
        // Note that this is different from the double's sign bit for -0. That's
        // intentional because -0 must be treated like 0.
        let y_sign = y < 0.0;
        if x_sign != y_sign {
            return unequal_sign(x_sign);
        }
        if y == 0.0 {
            return if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) {
                ComparisonResult::Equal
            } else {
                ComparisonResult::GreaterThan
            };
        }
        if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) {
            return ComparisonResult::LessThan;
        }
        let double_bits = bit_cast::<f64, usize>(&raw const y);
        let raw_exponent = (double_bits >> Double::PHYSICAL_SIGNIFICAND_SIZE) as i32 & 0x7FF;
        let mut mantissa = double_bits & Double::SIGNIFICAND_MASK;
        // Non-finite doubles are handled above.
        let exponent = raw_exponent - 0x3FF;
        if exponent < 0 {
            // The absolute value of the double is less than 1. Only 0n has an
            // absolute value smaller than that, but we've already covered that case.
            return absolute_greater(x_sign);
        }
        let x_length = BigIntBase::length(x.arrow().arrow().arrow() as *const BigIntBase);
        let x_msd = BigIntBase::digit(x.arrow().arrow().arrow() as *const BigIntBase, x_length.wrapping_sub(1));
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
            let digit = BigIntBase::digit(x.arrow().arrow().arrow() as *const BigIntBase, digit_index as u32);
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
            return absolute_less(x_sign);
        }
        ComparisonResult::Equal
    }
}

pub unsafe fn right_trim_string(
    isolate: *mut isolate::Isolate,
    string: DirectHandle<SeqOneByteString>,
    chars_allocated: i32,
    chars_written: i32,
) {
    if chars_written == chars_allocated {
        return;
    }
    let string_size = SeqOneByteString::size_for(chars_allocated);
    let needed_size = SeqOneByteString::size_for(chars_written);
    if needed_size < string_size && !HeapLayout::in_any_large_space(string.deref().base) {
        Heap::notify_object_size_change(
            isolate::Isolate::heap_mut(isolate),
            string.deref().base,
            string_size,
            needed_size,
            ClearRecordedSlots::new(false),
        );
    }
    String::set_length_with_release_store_tag(
        string.arrow().arrow().arrow() as *mut String,
        chars_written as u32,
        RELEASE_STORE,
    );
}

impl BigInt {
    pub unsafe fn to_string(
        isolate: *mut isolate::Isolate,
        bigint: DirectHandle<Self>,
        radix: i32,
        should_throw: ShouldThrow,
    ) -> MaybeHandle<String> {
        if BigIntBase::is_zero(bigint.arrow().arrow().arrow() as *const BigIntBase) {
            return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<factory::Factory>::zero_string::<
                isolate::Isolate,
            >(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ));
        }
        let sign = BigIntBase::sign(bigint.arrow().arrow().arrow() as *const BigIntBase);
        let chars_allocated: u32;
        let mut chars_written: u32;
        let result: Handle<SeqOneByteString>;
        if BigIntBase::length(bigint.arrow().arrow().arrow() as *const BigIntBase) == 1 && radix == 10 {
            // Fast path for the most common case, to avoid call/dispatch overhead.
            // The logic is the same as what the full implementation does below,
            // just inlined and specialized for the preconditions.
            // Microbenchmarks rejoice!
            let mut digit = BigIntBase::digit(bigint.arrow().arrow().arrow() as *const BigIntBase, 0);
            let bit_length = BigIntBase::DIGIT_BITS.wrapping_sub(count_leading_zeros_usize(digit));
            let shift: u32 = 7;
            // This is Math.log2(10) * (1 << kShift), scaled just far enough to
            // make the computations below always precise (after rounding).
            let shifted_bits_per_char: u32 = 425;
            chars_allocated = (bit_length << shift) / shifted_bits_per_char + 1 + sign as u32;
            result = FactoryBase::<factory::Factory>::new_raw_one_byte_string(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                chars_allocated,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            let start = SeqOneByteString::get_chars(result.arrow().arrow(), no_gc);
            let mut out = start.offset(chars_allocated as isize);
            while digit != 0 {
                out = out.sub(1);
                *out = (b'0' as usize + digit % 10) as u8;
                digit /= 10;
            }
            if sign {
                out = out.sub(1);
                *out = b'-';
            }
            if out == start {
                chars_written = chars_allocated;
            } else {
                // The result is one character shorter than predicted. This is
                // unavoidable, e.g. a 4-bit BigInt can be as big as "10" or as small as
                // "9", so we must allocate 2 characters for it, and will only later find
                // out whether all characters were used.
                chars_written = chars_allocated.wrapping_sub(rt::ptr_diff(out, start) as u32);
                rt::memmove(start as *mut rt::c_void, out as *const rt::c_void, chars_written as usize);
                rt::memset(
                    start.offset(chars_written as isize) as *mut rt::c_void,
                    0i32,
                    chars_allocated.wrapping_sub(chars_written) as usize,
                );
            }
        } else {
            // Generic path, handles anything.
            chars_allocated = to_string_result_length(
                BigIntBase::digits(bigint.arrow().arrow().arrow() as *const BigIntBase),
                radix,
                sign,
            );
            if chars_allocated > String::MAX_LENGTH {
                if matches!(should_throw, ShouldThrow::ThrowOnError) {
                    isolate::Isolate::throw(
                        isolate,
                        factory::Factory::new_invalid_string_length_error(isolate::Isolate::factory(isolate))
                            .deref_object(),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                } else {
                    return MaybeHandle::new();
                }
            }
            result = FactoryBase::<factory::Factory>::new_raw_one_byte_string(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                chars_allocated,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked();
            chars_written = chars_allocated;
            let no_gc = DisallowGarbageCollection::new();
            let characters = SeqOneByteString::get_chars(result.arrow().arrow(), no_gc) as *mut i8;
            let mut digits = BigIntBase::digits(bigint.arrow().arrow().arrow() as *const BigIntBase);
            let status = Processor::to_string(
                isolate::Isolate::bigint_processor(isolate),
                characters,
                &raw mut chars_written,
                &raw mut digits,
                radix,
                sign,
            );
            if matches!(status, Status::Interrupted) {
                isolate::Isolate::terminate_execution(isolate);
                return MaybeHandle::new();
            }
        }
        // Right-trim any over-allocation (which can happen due to conservative
        // estimates).
        right_trim_string(
            isolate,
            DirectHandle::<SeqOneByteString>::from_handle(result),
            chars_allocated as i32,
            chars_written as i32,
        );
        MaybeHandle::from_handle::<SeqOneByteString>(result)
    }

    /// Like the above, but adapted for the needs of producing error messages:
    /// doesn't care about termination requests, and returns a default string
    /// for inputs beyond a relatively low upper bound.
    pub unsafe fn no_side_effects_to_string(
        isolate: *mut isolate::Isolate,
        bigint: DirectHandle<Self>,
    ) -> DirectHandle<String> {
        if BigIntBase::is_zero(bigint.arrow().arrow().arrow() as *const BigIntBase) {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<factory::Factory>::zero_string::<
                isolate::Isolate,
            >(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ));
        }
        // The threshold is chosen such that the operation will be fast enough to
        // not need interrupt checks. This function is meant for producing human-
        // readable error messages, so super-long results aren't useful anyway.
        if BigIntBase::length(bigint.arrow().arrow().arrow() as *const BigIntBase) > 100 {
            return DirectHandle::from_handle(factory::Factory::new_string_from_static_chars::<22>(
                isolate::Isolate::factory(isolate),
                rt::literal(b"<a very large BigInt>\0"),
                AllocationType::Young,
            ));
        }
        let chars_allocated = to_string_result_length(
            BigIntBase::digits(bigint.arrow().arrow().arrow() as *const BigIntBase),
            10,
            BigIntBase::sign(bigint.arrow().arrow().arrow() as *const BigIntBase),
        );
        let result = DirectHandle::<SeqOneByteString>::from_handle(
            FactoryBase::<factory::Factory>::new_raw_one_byte_string(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                chars_allocated,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        );
        let mut chars_written = chars_allocated;
        let no_gc = DisallowGarbageCollection::new();
        let characters = SeqOneByteString::get_chars(result.arrow().arrow().arrow(), no_gc) as *mut i8;
        let mut digits = BigIntBase::digits(bigint.arrow().arrow().arrow() as *const BigIntBase);
        // Resetting the budget should be enough to make sure the following ToString()
        // can complete without checking for (termination) interrupt requests.
        Processor::reset_interrupt_check_budget(isolate::Isolate::bigint_processor(isolate));
        Processor::to_string(
            isolate::Isolate::bigint_processor(isolate),
            characters,
            &raw mut chars_written,
            &raw mut digits,
            10,
            BigIntBase::sign(bigint.arrow().arrow().arrow() as *const BigIntBase),
        );
        right_trim_string(isolate, result, chars_allocated as i32, chars_written as i32);
        DirectHandle::from_direct_handle_seq_one_byte_string(result)
    }

    pub unsafe fn from_number(isolate: *mut isolate::Isolate, number: DirectHandle<Object>) -> MaybeHandle<Self> {
        if HeapObject::is_smi_object(number.deref_object()) {
            return MaybeHandle::from_handle::<Self>(MutableBigInt::new_from_int(
                isolate,
                Smi::to_int(number.deref_object()),
            ));
        }
        let value = HeapNumber::value(
            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(number.deref_object()).arrow(),
        );
        if !isfinite_f64(value) || double_to_integer(value) != value {
            isolate::Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    factory::Factory::new_range_error_with_args_object(
                        isolate::Isolate::factory(isolate),
                        MessageTemplate::BigIntFromNumber,
                        number,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle::<Self>(MutableBigInt::new_from_double(isolate, value))
    }

    /// ECMAScript's ToBigInt (throws for Number input)
    pub unsafe fn from_object_direct_handle(
        isolate: *mut isolate::Isolate,
        mut obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        if is_js_receiver(obj.deref_object()) {
            if !JSReceiver::to_primitive_direct_handle(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(obj),
                ToPrimitiveHint::Number,
            )
            .to(&raw mut obj)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        if is_boolean(obj.deref_object()) {
            return MaybeDirectHandle::from_handle::<Self>(MutableBigInt::new_from_int(
                isolate,
                Object::boolean_value::<isolate::Isolate>(obj.deref_object(), isolate) as i32,
            ));
        }
        if is_bigint(obj.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(
                cast::<DirectHandle<Object>, DirectHandle<Self>, Self, Object>(obj),
            );
        }
        if is_string(obj.deref_object()) {
            let mut n = DirectHandle::<Self>::new();
            if !string_to_bigint(isolate, cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(obj))
                .to_handle_direct_handle(&raw mut n)
            {
                if isolate::Isolate::has_exception(isolate) {
                    return MaybeDirectHandle::new();
                } else {
                    let mut str_ = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(obj);
                    let max_rendered_length: u32 = 1000;
                    if String::length(str_.arrow().arrow().arrow()) > max_rendered_length {
                        let factory = isolate::Isolate::factory(isolate);
                        let prefix = DirectHandle::<String>::from_handle(factory::Factory::new_proper_sub_string(
                            factory,
                            str_,
                            0,
                            max_rendered_length,
                        ));
                        let ellipsis = DirectHandle::<SeqTwoByteString>::from_handle(
                            FactoryBase::<factory::Factory>::new_raw_two_byte_string(
                                factory as *mut FactoryBase<factory::Factory>,
                                1,
                                AllocationType::Young,
                                AllocationHint::new(),
                            )
                            .to_handle_checked(),
                        );
                        SeqTwoByteString::seq_two_byte_string_set(ellipsis.arrow().arrow().arrow(), 0, 0x2026);
                        // TODO(42203211): The cast below should not be necessary. Let's
                        // remove it, when NewConsString is not templatized by the handle
                        // type.
                        str_ = FactoryBase::<factory::Factory>::new_cons_string_left_direct_handle(
                            factory as *mut FactoryBase<factory::Factory>,
                            prefix,
                            cast::<DirectHandle<SeqTwoByteString>, DirectHandle<String>, String, SeqTwoByteString>(
                                ellipsis,
                            ),
                            AllocationType::Young,
                        )
                        .to_handle_checked();
                    }
                    isolate::Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            factory::Factory::new_syntax_error_with_args_direct_handle(
                                isolate::Isolate::factory(isolate),
                                MessageTemplate::BigIntFromObject,
                                str_,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
            }
            return MaybeDirectHandle::from_direct_handle(n);
        }
        isolate::Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                factory::Factory::new_type_error_with_args_object(
                    isolate::Isolate::factory(isolate),
                    MessageTemplate::BigIntFromObject,
                    obj,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }

    pub unsafe fn from_object_handle(isolate: *mut isolate::Isolate, mut obj: Handle<Object>) -> MaybeHandle<Self> {
        if is_js_receiver(obj.deref_object()) {
            if !JSReceiver::to_primitive_handle(
                isolate,
                cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(obj),
                ToPrimitiveHint::Number,
            )
            .to(&raw mut obj)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        if is_boolean(obj.deref_object()) {
            return MaybeHandle::from_handle::<Self>(MutableBigInt::new_from_int(
                isolate,
                Object::boolean_value::<isolate::Isolate>(obj.deref_object(), isolate) as i32,
            ));
        }
        if is_bigint(obj.deref_object()) {
            return MaybeHandle::from_handle::<Self>(cast::<Handle<Object>, Handle<Self>, Self, Object>(obj));
        }
        if is_string(obj.deref_object()) {
            let mut n = Handle::<Self>::new();
            if !string_to_bigint(
                isolate,
                DirectHandle::<String>::from_handle(cast::<Handle<Object>, Handle<String>, String, Object>(obj)),
            )
            .to_handle(&raw mut n)
            {
                if isolate::Isolate::has_exception(isolate) {
                    return MaybeHandle::new();
                } else {
                    let mut str_ =
                        DirectHandle::<String>::from_handle(cast::<Handle<Object>, Handle<String>, String, Object>(
                            obj,
                        ));
                    let max_rendered_length: u32 = 1000;
                    if String::length(str_.arrow().arrow().arrow()) > max_rendered_length {
                        let factory = isolate::Isolate::factory(isolate);
                        let prefix = DirectHandle::<String>::from_handle(factory::Factory::new_proper_sub_string(
                            factory,
                            str_,
                            0,
                            max_rendered_length,
                        ));
                        let ellipsis = DirectHandle::<SeqTwoByteString>::from_handle(
                            FactoryBase::<factory::Factory>::new_raw_two_byte_string(
                                factory as *mut FactoryBase<factory::Factory>,
                                1,
                                AllocationType::Young,
                                AllocationHint::new(),
                            )
                            .to_handle_checked(),
                        );
                        SeqTwoByteString::seq_two_byte_string_set(ellipsis.arrow().arrow().arrow(), 0, 0x2026);
                        // TODO(42203211): The cast below should not be necessary. Let's
                        // remove it, when NewConsString is not templatized by the handle
                        // type.
                        str_ = FactoryBase::<factory::Factory>::new_cons_string_left_direct_handle(
                            factory as *mut FactoryBase<factory::Factory>,
                            prefix,
                            cast::<DirectHandle<SeqTwoByteString>, DirectHandle<String>, String, SeqTwoByteString>(
                                ellipsis,
                            ),
                            AllocationType::Young,
                        )
                        .to_handle_checked();
                    }
                    isolate::Isolate::throw(
                        isolate,
                        TaggedObject::from_tagged_impl(
                            factory::Factory::new_syntax_error_with_args_direct_handle(
                                isolate::Isolate::factory(isolate),
                                MessageTemplate::BigIntFromObject,
                                str_,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                }
            }
            return MaybeHandle::from_handle::<Self>(n);
        }
        isolate::Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                factory::Factory::new_type_error_with_args::<Handle<Object>, Object>(
                    isolate::Isolate::factory(isolate),
                    MessageTemplate::BigIntFromObject,
                    obj,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }

    /// "The Number value for x", see:
    /// https://tc39.es/ecma262/#sec-ecmascript-language-types-number-type
    /// Returns a Smi or HeapNumber.
    pub unsafe fn to_number(isolate: *mut isolate::Isolate, x: DirectHandle<Self>) -> DirectHandle<Number> {
        if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) {
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(Smi::zero(), isolate));
        }
        if BigIntBase::length(x.arrow().arrow().arrow() as *const BigIntBase) == 1
            && BigIntBase::digit(x.arrow().arrow().arrow() as *const BigIntBase, 0) < Smi::MAX_VALUE as usize
        {
            let mut value = BigIntBase::digit(x.arrow().arrow().arrow() as *const BigIntBase, 0) as i32;
            if BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase) {
                value = value.wrapping_neg();
            }
            return DirectHandle::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(value),
                isolate,
            ));
        }
        let result = MutableBigInt::to_double(DirectHandle::<BigIntBase>::from_direct_handle_bigint(x));
        DirectHandle::from_handle_heap_number(FactoryBase::<factory::Factory>::new_heap_number_young(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            result,
        ))
    }
}

impl MutableBigInt {
    pub unsafe fn to_double(x: DirectHandle<BigIntBase>) -> f64 {
        if BigIntBase::is_zero(x.arrow().arrow().arrow()) {
            return 0.0;
        }
        let x_length = BigIntBase::length(x.arrow().arrow().arrow());
        let x_msd = BigIntBase::digit(x.arrow().arrow().arrow(), x_length.wrapping_sub(1));
        let msd_leading_zeros = count_leading_zeros_usize(x_msd);
        let x_bitlength = x_length.wrapping_mul(BigIntBase::DIGIT_BITS).wrapping_sub(msd_leading_zeros);
        if x_bitlength > 1024 {
            return if BigIntBase::sign(x.arrow().arrow().arrow()) { -f64::INFINITY } else { f64::INFINITY };
        }
        let mut exponent = x_bitlength.wrapping_sub(1) as usize;
        // We need the most significant bit shifted to the position of a double's
        // "hidden bit". We also need to hide that MSB, so we shift it out.
        let mut current_digit = x_msd;
        let mut digit_index = x_length.wrapping_sub(1);
        let shift = msd_leading_zeros.wrapping_add(1) + (64 - BigIntBase::DIGIT_BITS);
        let mut mantissa: usize = if shift == 64 { 0 } else { current_digit.wrapping_shl(shift) };
        mantissa >>= 12;
        let mut mantissa_bits_unset = shift.wrapping_sub(12) as i32;
        // If not all mantissa bits are defined yet, get more digits as needed.
        if mantissa_bits_unset >= BigIntBase::DIGIT_BITS as i32 && digit_index > 0 {
            digit_index -= 1;
            current_digit = BigIntBase::digit(x.arrow().arrow().arrow(), digit_index);
            mantissa |= current_digit.wrapping_shl(mantissa_bits_unset as u32 - BigIntBase::DIGIT_BITS);
            mantissa_bits_unset -= BigIntBase::DIGIT_BITS as i32;
        }
        if mantissa_bits_unset > 0 && digit_index > 0 {
            digit_index -= 1;
            current_digit = BigIntBase::digit(x.arrow().arrow().arrow(), digit_index);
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
                    return if BigIntBase::sign(x.arrow().arrow().arrow()) { -f64::INFINITY } else { f64::INFINITY };
                }
            }
        }
        // Assemble the result.
        let sign_bit: usize = if BigIntBase::sign(x.arrow().arrow().arrow()) { 1 << 63 } else { 0 };
        exponent = exponent.wrapping_add(0x3FF) << Double::PHYSICAL_SIGNIFICAND_SIZE;
        let double_bits = sign_bit | exponent | mantissa;
        bit_cast::<usize, f64>(&raw const double_bits)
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
            // {current_digit} fit the mantissa exactly; look at the next digit.
            if digit_index == 0 {
                return MutableBigIntRounding::RoundDown;
            }
            digit_index = digit_index.wrapping_sub(1);
            current_digit = BigIntBase::digit(x.arrow().arrow().arrow(), digit_index as u32);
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
            if BigIntBase::digit(x.arrow().arrow().arrow(), digit_index as u32) != 0 {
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
        isolate: *mut isolate::Isolate,
        x: DirectHandle<BigIntBase>,
        sign: bool,
        result_storage: Tagged<Self>,
    ) -> MaybeHandle<Self> {
        let input_length = BigIntBase::length(x.arrow().arrow().arrow());
        // The addition will overflow into a new digit if all existing digits are
        // at maximum.
        let mut will_overflow = true;
        for i in 0..input_length {
            if !Self::digit_ismax(BigIntBase::digit(x.arrow().arrow().arrow(), i)) {
                will_overflow = false;
                break;
            }
        }
        let result_length = input_length.wrapping_add(will_overflow as u32);
        let mut result = Handle::<Self>::with_object(result_storage, isolate);
        if result_storage.base.is_null() {
            if !Self::make::<isolate::Isolate, factory::Factory>(isolate, result_length, AllocationType::Young)
                .to_handle(&raw mut result)
            {
                return MaybeHandle::new();
            }
        }
        if input_length == 0 {
            Self::set_digit(result.arrow().arrow(), 0, 1);
        } else if input_length == 1 && !will_overflow {
            Self::set_digit(result.arrow().arrow(), 0, BigIntBase::digit(x.arrow().arrow().arrow(), 0).wrapping_add(1));
        } else {
            add_one(Self::rw_digits(result.arrow().arrow()), BigIntBase::digits(x.arrow().arrow().arrow()));
        }
        Self::set_sign(result.arrow().arrow(), sign);
        MaybeHandle::from_handle::<Self>(result)
    }

    /// Subtracts 1 from the absolute value of {x}. {x} must not be zero.
    pub unsafe fn absolute_sub_one(isolate: *mut isolate::Isolate, x: DirectHandle<BigIntBase>) -> Handle<Self> {
        let length = BigIntBase::length(x.arrow().arrow().arrow());
        let result = Self::make::<isolate::Isolate, factory::Factory>(isolate, length, AllocationType::Young)
            .to_handle_checked();
        if length == 1 {
            Self::set_digit(result.arrow().arrow(), 0, BigIntBase::digit(x.arrow().arrow().arrow(), 0).wrapping_sub(1));
        } else {
            subtract_one(Self::rw_digits(result.arrow().arrow()), BigIntBase::digits(x.arrow().arrow().arrow()));
        }
        result
    }
}

pub unsafe fn terminate(isolate: *mut isolate::Isolate) { isolate::Isolate::terminate_execution(isolate); }

rt::forward!(*mut isolate::Isolate as Terminate: terminate(isolate: Self) = terminate);

/// {LocalIsolate} doesn't support interruption or termination.
pub unsafe fn terminate_local_isolate(isolate: *mut LocalIsolate) { unreachable!() }

rt::forward!(*mut LocalIsolate as Terminate: terminate(isolate: Self) = terminate_local_isolate);

pub trait Terminate: Sized {
    unsafe fn terminate(isolate: Self);
}

impl BigInt {
    /// Special functions for ValueSerializer/ValueDeserializer:
    /// The serialization format MUST NOT CHANGE without updating the format
    /// version in value-serializer.cc!
    pub unsafe fn get_bitfield_for_serialization(this: *const Self) -> u32 {
        // In order to make the serialization format the same on 32/64 bit builds,
        // we convert the length-in-digits to length-in-bytes for serialization.
        // Being able to do this depends on having enough LengthBitsForSerialization:
        const { assert!(BigIntBase::MAX_LENGTH * BigIntBase::DIGIT_SIZE <= BitField::<u32, 1, 31, u32>::MAX) };
        let bytelength = BigIntBase::length(this as *const BigIntBase).wrapping_mul(BigIntBase::DIGIT_SIZE);
        <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(BigIntBase::sign(this as *const BigIntBase))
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
    pub unsafe fn serialize_digits(this: *mut Self, storage: *mut u8, storage_length: usize) {
        let num_digits_to_write = storage_length / BigIntBase::DIGIT_SIZE as usize;
        // {storage_length} should have been computed from {length()}.
        rt::memcpy(
            storage as *mut rt::c_void,
            BigIntBase::raw_digits_mut(this as *mut BigIntBase) as *const rt::c_void,
            num_digits_to_write * BigIntBase::DIGIT_SIZE as usize,
        );
    }

    /// The serialization format MUST NOT CHANGE without updating the format
    /// version in value-serializer.cc!
    pub unsafe fn from_serialized_digits(
        isolate: *mut isolate::Isolate,
        bitfield: u32,
        digits_storage: ConstVector<u8>,
    ) -> MaybeDirectHandle<Self> {
        let bytelength = BitField::<u32, 1, 31, u32>::decode::<{ BIT_FIELD_MASK_1 }, { BIT_FIELD_SHIFT_1 }>(bitfield);
        let sign = <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(bitfield);
        let length = bytelength.wrapping_add(BigIntBase::DIGIT_SIZE).wrapping_sub(1) / BigIntBase::DIGIT_SIZE; // Round up.
        // There is no -0n. Reject corrupted serialized data.
        if length == 0 && sign == true {
            return MaybeDirectHandle::new();
        }
        let result = cast::<Handle<FreshlyAllocatedBigInt>, Handle<MutableBigInt>, MutableBigInt, FreshlyAllocatedBigInt>(
            FactoryBase::<factory::Factory>::new_bigint::<isolate::Isolate>(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                length,
                AllocationType::Young,
            ),
        );
        MutableBigInt::initialize_bitfield(result.arrow().arrow(), sign, length);
        let digits = BigIntBase::raw_digits_mut(result.arrow().arrow() as *mut BigIntBase)
            as *mut UnalignedValueMember<usize, 8>;
        rt::memcpy(digits as *mut rt::c_void, digits_storage.begin() as *const rt::c_void, bytelength as usize);
        let padding_start = (digits as usize).wrapping_add(bytelength as usize) as *mut rt::c_void;
        rt::memset(padding_start, 0i32, (length * BigIntBase::DIGIT_SIZE).wrapping_sub(bytelength) as usize);
        MaybeDirectHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn as_int_n(isolate: *mut isolate::Isolate, n: usize, x: DirectHandle<Self>) -> DirectHandle<Self> {
        if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) || n > BigIntBase::MAX_BITS as usize {
            return x;
        }
        if n == 0 {
            return DirectHandle::from_handle(MutableBigInt::zero::<isolate::Isolate, factory::Factory>(
                isolate,
                AllocationType::Young,
            ));
        }
        let needed_length = as_int_n_result_length(
            BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
            BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase),
            n as u32,
        );
        if needed_length < 0 {
            return x;
        }
        let result = MutableBigInt::make::<isolate::Isolate, factory::Factory>(
            isolate,
            needed_length as u32,
            AllocationType::Young,
        )
        .to_handle_checked();
        let negative = as_int_n(
            MutableBigInt::rw_digits(result.arrow().arrow()),
            BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
            BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase),
            n as u32,
        );
        MutableBigInt::set_sign(result.arrow().arrow(), negative);
        DirectHandle::from_handle(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn as_uint_n(
        isolate: *mut isolate::Isolate,
        n: usize,
        x: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Self> {
        if BigIntBase::is_zero(x.arrow().arrow().arrow() as *const BigIntBase) {
            return MaybeDirectHandle::from_direct_handle(x);
        }
        if n == 0 {
            return MaybeDirectHandle::from_handle::<Self>(MutableBigInt::zero::<isolate::Isolate, factory::Factory>(
                isolate,
                AllocationType::Young,
            ));
        }
        let result: Handle<MutableBigInt>;
        if BigIntBase::sign(x.arrow().arrow().arrow() as *const BigIntBase) {
            if n > BigIntBase::MAX_BITS as usize {
                return MaybeDirectHandle::from_maybe_handle(throw_bigint_too_big::<Self>(isolate));
            }
            let result_length = as_uint_n_neg_result_length(n as u32);
            result = MutableBigInt::make::<isolate::Isolate, factory::Factory>(
                isolate,
                result_length,
                AllocationType::Young,
            )
            .to_handle_checked();
            as_uint_n_neg(
                MutableBigInt::rw_digits(result.arrow().arrow()),
                BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
                n as u32,
            );
        } else {
            if n >= BigIntBase::MAX_BITS as usize {
                return MaybeDirectHandle::from_direct_handle(x);
            }
            let result_length = as_uint_n_pos_result_length(
                BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
                n as u32,
            );
            if result_length < 0 {
                return MaybeDirectHandle::from_direct_handle(x);
            }
            result = MutableBigInt::make::<isolate::Isolate, factory::Factory>(
                isolate,
                result_length as u32,
                AllocationType::Young,
            )
            .to_handle_checked();
            as_uint_n_pos(
                MutableBigInt::rw_digits(result.arrow().arrow()),
                BigIntBase::digits(x.arrow().arrow().arrow() as *const BigIntBase),
                n as u32,
            );
        }
        MaybeDirectHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn from_words64(
        isolate: *mut isolate::Isolate,
        sign_bit: i32,
        words64_count: u32,
        words: *const usize,
    ) -> MaybeDirectHandle<Self> {
        if words64_count > BigIntBase::MAX_LENGTH / (64 / BigIntBase::DIGIT_BITS) {
            return MaybeDirectHandle::from_maybe_handle(throw_bigint_too_big::<Self>(isolate));
        }
        if words64_count == 0 {
            return MaybeDirectHandle::from_handle::<Self>(MutableBigInt::zero::<isolate::Isolate, factory::Factory>(
                isolate,
                AllocationType::Young,
            ));
        }
        const { assert!(BigIntBase::DIGIT_BITS == 64 || BigIntBase::DIGIT_BITS == 32) };
        let mut length: u32 = 64 / BigIntBase::DIGIT_BITS * words64_count;
        if BigIntBase::DIGIT_BITS == 32 && (*words.offset((words64_count - 1) as isize) as u64) < 1 << 32 {
            length = length.wrapping_sub(1);
        }
        let mut result = Handle::<MutableBigInt>::new();
        if !MutableBigInt::make::<isolate::Isolate, factory::Factory>(isolate, length, AllocationType::Young)
            .to_handle(&raw mut result)
        {
            return MaybeDirectHandle::new();
        }
        MutableBigInt::set_sign(result.arrow().arrow(), sign_bit != 0);
        if BigIntBase::DIGIT_BITS == 64 {
            for i in 0..length {
                MutableBigInt::set_digit(result.arrow().arrow(), i, *words.offset(i as isize));
            }
        } else {
            let mut i: u32 = 0;
            while i < length {
                let lo = *words.offset((i / 2) as isize);
                let hi = *words.offset((i / 2) as isize) >> 32;
                MutableBigInt::set_digit(result.arrow().arrow(), i, lo);
                if i + 1 < length {
                    MutableBigInt::set_digit(result.arrow().arrow(), i + 1, hi);
                }
                i = i.wrapping_add(2);
            }
        }
        MaybeDirectHandle::from_handle::<Self>(MutableBigInt::make_immutable_handle(result))
    }

    pub unsafe fn words64_count(this: *mut Self) -> u32 {
        const { assert!(BigIntBase::DIGIT_BITS == 64 || BigIntBase::DIGIT_BITS == 32) };
        BigIntBase::length(this as *const BigIntBase).wrapping_add(if BigIntBase::DIGIT_BITS == 32
            && BigIntBase::length(this as *const BigIntBase) % 2 == 1
        {
            1i32
        } else {
            0i32
        } as u32)
    }

    pub unsafe fn to_words_array64(this: *mut Self, sign_bit: *mut i32, words64_count: *mut u32, words: *mut usize) {
        *sign_bit = BigIntBase::sign(this as *const BigIntBase) as i32;
        let mut available_words = *words64_count;
        *words64_count = Self::words64_count(this);
        if available_words == 0 {
            return;
        }
        let len = BigIntBase::length(this as *const BigIntBase);
        if BigIntBase::DIGIT_BITS == 64 {
            let mut i: u32 = 0;
            while i < len && i < available_words {
                *words.offset(i as isize) = BigIntBase::digit(this as *const BigIntBase, i);
                i += 1;
            }
        } else {
            let mut i: u32 = 0;
            while i < len && available_words > 0 {
                let lo = BigIntBase::digit(this as *const BigIntBase, i);
                let hi: usize = if i + 1 < len { BigIntBase::digit(this as *const BigIntBase, i + 1) } else { 0 };
                *words.offset((i / 2) as isize) = lo | (hi << 32);
                available_words -= 1;
                i = i.wrapping_add(2);
            }
        }
    }
}

impl MutableBigInt {
    /// Returns the least significant 64 bits, simulating two's complement
    /// representation.
    pub unsafe fn get_raw_bits(x: *mut BigIntBase, lossless: *mut bool) -> usize {
        if !lossless.is_null() {
            *lossless = true;
        }
        if BigIntBase::is_zero(x) {
            return 0;
        }
        let len = BigIntBase::length(x);
        const { assert!(BigIntBase::DIGIT_BITS == 64 || BigIntBase::DIGIT_BITS == 32) };
        if !lossless.is_null() && len > 64 / BigIntBase::DIGIT_BITS {
            *lossless = false;
        }
        let mut raw = BigIntBase::digit(x, 0);
        if BigIntBase::DIGIT_BITS == 32 && len > 1 {
            raw |= BigIntBase::digit(x, 1) << 32;
        }
        // Simulate two's complement. MSVC dislikes "-raw".
        if BigIntBase::sign(x) { (!raw).wrapping_add(1) } else { raw }
    }
}

impl BigInt {
    pub unsafe fn as_int64(this: *mut Self, lossless: *mut bool) -> isize {
        let raw = MutableBigInt::get_raw_bits(this as *mut BigIntBase, lossless);
        let result = raw as isize;
        if !lossless.is_null() && (result < 0) != BigIntBase::sign(this as *const BigIntBase) {
            *lossless = false;
        }
        result
    }

    pub unsafe fn as_uint64(this: *mut Self, lossless: *mut bool) -> usize {
        let result = MutableBigInt::get_raw_bits(this as *mut BigIntBase, lossless);
        if !lossless.is_null() && BigIntBase::sign(this as *const BigIntBase) {
            *lossless = false;
        }
        result
    }
}

impl MutableBigInt {
    pub unsafe fn set_64_bits(this: *mut Self, bits: usize) {
        const { assert!(BigIntBase::DIGIT_BITS == 64 || BigIntBase::DIGIT_BITS == 32) };
        if BigIntBase::DIGIT_BITS == 64 {
            Self::set_digit(this, 0, bits);
        } else {
            Self::set_digit(this, 0, bits & 0xFFFFFFFF);
            Self::set_digit(this, 1, bits >> 32);
        }
    }
}

impl BigIntBase {
    pub unsafe fn bigint_base_short_print(this: *mut Self, os: *mut ostream) {
        if Self::sign(this) {
            print_str(os, c"-".as_ptr());
        }
        let len = Self::length(this);
        if len == 0 {
            print_str(os, c"0".as_ptr());
            return;
        }
        if len > 1 {
            print_str(os, c"...".as_ptr());
        }
        ostream::shl_usize(os, Self::digit(this, 0));
    }
}

pub unsafe fn mutable_bigint_absolute_add_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    let mut r = MutableBigInt::rw_digits(result.arrow());
    let top_digit = add_digits_(
        r,
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    // Our result size prediction for addition is currently not very precise,
    // so the top digit is very often zero.
    // TODO(jkummerow): Consider predicting the result size more precisely.
    MutableBigInt::canonicalize_with_length(result, Digits::len(&raw mut r.base), top_digit);
}

pub unsafe fn mutable_bigint_absolute_sub_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    let mut r = MutableBigInt::rw_digits(result.arrow());
    let top_digit = subtract_digits_(
        r,
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    MutableBigInt::canonicalize_with_length(result, Digits::len(&raw mut r.base), top_digit);
}

/// Returns 0 if it succeeded to obtain the result of multiplication.
/// Returns 1 if the computation is interrupted.
pub unsafe fn mutable_bigint_absolute_mul_and_canonicalize(
    result_addr: usize,
    x_addr: usize,
    y_addr: usize,
    isolate_addr: usize,
) -> i32 {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    let mut x_2 = BigIntBase::digits(x.arrow() as *const BigIntBase);
    let mut y_2 = BigIntBase::digits(y.arrow() as *const BigIntBase);
    let mut z = MutableBigInt::rw_digits(result.arrow());
    let pair { first: success, second: top_digit } = multiply_small(&raw mut z, &raw mut x_2, &raw mut y_2);
    if success {
        MutableBigInt::canonicalize_with_length(result, Digits::len(&raw mut z.base), top_digit);
        return 0;
    }
    let isolate = isolate_addr as *mut isolate::Isolate;
    let status =
        Processor::multiply_large(isolate::Isolate::bigint_processor(isolate), &raw mut z, &raw mut x_2, &raw mut y_2);
    if matches!(status, Status::Interrupted) {
        return 1;
    }
    MutableBigInt::canonicalize_with_length(result, Digits::len(&raw mut z.base), Digits::msd(&raw mut z.base));
    0
}

pub unsafe fn mutable_bigint_absolute_div_and_canonicalize(
    result_addr: usize,
    x_addr: usize,
    y_addr: usize,
    isolate_addr: usize,
) -> i32 {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    let mut x_2 = BigIntBase::digits(x.arrow() as *const BigIntBase);
    let mut y_2 = BigIntBase::digits(y.arrow() as *const BigIntBase);
    let mut z = MutableBigInt::rw_digits(result.arrow());
    let pair { first: success, second: top_digit } = divide_small(&raw mut z, x_2, &raw mut y_2);
    if success {
        MutableBigInt::canonicalize_with_length(result, Digits::len(&raw mut z.base), top_digit);
        return 0;
    }
    let isolate = isolate_addr as *mut isolate::Isolate;
    let status =
        Processor::divide_large(isolate::Isolate::bigint_processor(isolate), &raw mut z, &raw mut x_2, &raw mut y_2);
    if matches!(status, Status::Interrupted) {
        return 1;
    }
    MutableBigInt::canonicalize_with_length(result, Digits::len(&raw mut z.base), Digits::msd(&raw mut z.base));
    0
}

pub unsafe fn mutable_bigint_absolute_mod_and_canonicalize(
    result_addr: usize,
    x_addr: usize,
    y_addr: usize,
    isolate_addr: usize,
) -> i32 {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    // Check for the cached fast path first. This code is tuned to avoid
    // overhead, which includes ordering operations such that as little
    // spilling as possible is necessary.
    let isolate = isolate_addr as *mut isolate::Isolate;
    let heap = isolate::Isolate::heap_mut(isolate);
    if y.base.base.eq(Heap::cached_bigint_divisor(heap).base) {
        let mut x_2 = BigIntBase::digits(x.arrow() as *const BigIntBase);
        let processor = isolate::Isolate::bigint_processor(isolate);
        if Digits::len(&raw mut x_2) <= 2u32.wrapping_mul(Digits::len(Processor::get_cached_divisor(processor))) {
            let mut z = MutableBigInt::rw_digits(result.arrow());
            let top_digit = Processor::cached_mod(processor, &raw mut z, &raw mut x_2);
            MutableBigInt::canonicalize_with_length(result, Digits::len(&raw mut z.base), top_digit);
            return 0;
        }
        // Note for future improvements: it might be nice to support bigger
        // X.len(), e.g. by proceeding in two steps, or by caching a larger
        // inverse (and perhaps only using parts of it as needed).
    } else {
        let processor = isolate::Isolate::bigint_processor(isolate);
        let mut y_2 = BigIntBase::digits(y.arrow() as *const BigIntBase);
        if y.base.base.eq(Heap::next_cached_bigint_divisor(heap).base) {
            // If we didn't have a cache hit, see if it's time to cache the current
            // divisor now. Only cache divisors that we see a lot.
            if Processor::inc_divisor_count(processor) == CACHING_THRESHOLD {
                sbxcheck!(
                    Digits::len(&raw mut y_2) >= 2
                        && Digits::len(&raw mut y_2) <= Processor::MAX_CACHED_MOD_DIVISOR_SIZE,
                    c"Y.len() >= 2 && Y.len() <= bigint::Processor::kMaxCachedModDivisorSize"
                );
                Heap::set_cached_bigint_divisor_bigint(heap, y);
                if matches!(Processor::cached_mod_make_inverse(processor, &raw mut y_2), Status::Interrupted) {
                    return 1;
                }
            }
        } else if Digits::len(&raw mut y_2) >= 2 && Digits::len(&raw mut y_2) <= Processor::MAX_CACHED_MOD_DIVISOR_SIZE
        {
            Heap::set_next_cached_bigint_divisor_bigint(heap, y);
            Processor::reset_divisor_count(processor);
        }
    }
    let mut x_2 = BigIntBase::digits(x.arrow() as *const BigIntBase);
    let mut y_2 = BigIntBase::digits(y.arrow() as *const BigIntBase);
    let mut z = MutableBigInt::rw_digits(result.arrow());
    let pair { first: success, second: top_digit } = modulo_small(&raw mut z, &raw mut x_2, &raw mut y_2);
    if success {
        MutableBigInt::canonicalize_with_length(result, Digits::len(&raw mut z.base), top_digit);
        return 0;
    }
    let status =
        Processor::modulo_large(isolate::Isolate::bigint_processor(isolate), &raw mut z, &raw mut x_2, &raw mut y_2);
    if matches!(status, Status::Interrupted) {
        return 1;
    }
    MutableBigInt::canonicalize_with_length(result, Digits::len(&raw mut z.base), Digits::msd(&raw mut z.base));
    0
}

/// If we didn't have a cache hit, see if it's time to cache the current
/// divisor now. Only cache divisors that we see a lot.
pub const CACHING_THRESHOLD: i32 = 100;

pub unsafe fn mutable_bigint_bitwise_and_pos_pos_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    bitwise_and_pos_pos(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_and_neg_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    bitwise_and_neg_neg(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_and_pos_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    bitwise_and_pos_neg(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_or_pos_pos_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    bitwise_or_pos_pos(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_or_neg_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    bitwise_or_neg_neg(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_or_pos_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    bitwise_or_pos_neg(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_xor_pos_pos_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    bitwise_xor_pos_pos(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_xor_neg_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    bitwise_xor_neg_neg(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_bitwise_xor_pos_neg_and_canonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let y = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(y_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    bitwise_xor_pos_neg(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        BigIntBase::digits(y.arrow() as *const BigIntBase),
    );
    MutableBigInt::canonicalize(result);
}

pub unsafe fn mutable_bigint_left_shift_and_canonicalize(result_addr: usize, x_addr: usize, shift: isize) {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    left_shift(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        shift as usize,
    );
    MutableBigInt::canonicalize(result);
}

pub unsafe fn right_shift_result_length(x_addr: usize, x_sign: u32, shift: isize) -> u32 {
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let mut state = RightShiftState::new();
    let length = bigint::right_shift_result_length(
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        x_sign != 0,
        shift as usize,
        &raw mut state,
    );
    // Must match the same-named constant in builtins-bigint.tq!
    // TODO(jkummerow): Make this more robust.
    // {length} should be non-negative and fit in 30 bits.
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
    let x = cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(TaggedObject::with_o(x_addr));
    let result = cast::<TaggedObject, Tagged<MutableBigInt>, MutableBigInt, Object>(TaggedObject::with_o(result_addr));
    let state = RightShiftState { must_round_down: must_round_down == 1 };
    right_shift(
        MutableBigInt::rw_digits(result.arrow()),
        BigIntBase::digits(x.arrow() as *const BigIntBase),
        shift as usize,
        &raw const state,
    );
    MutableBigInt::canonicalize(result);
}
