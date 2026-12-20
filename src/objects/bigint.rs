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

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_38e2d, v8_Nothing_135_9b137};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, atomic_u32};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed};
use crate::lib::__math::abs::abs_i32;
use crate::lib::__math::traits::{isfinite_f64, isnan_f64};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::opaque::ClearRecordedSlotsTag;
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_u32_1_31, BitField_u32_8_24, base_kMask_65ab0, base_kMask_e2ccc, base_kShift_185f4,
    base_kShift_20d63, base_kShift_41d33,
};
use crate::src::base::hashing::{hash32, hash64};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::numbers::double::Double;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::bigint::bigint::{
    AddOne, AddSigned, AddSignedResultLength, Add_Digits, AsIntN, AsIntNResultLength, AsUintN_Neg,
    AsUintN_Neg_ResultLength, AsUintN_Pos, AsUintN_Pos_ResultLength, BitwiseAnd_NegNeg, BitwiseAnd_PosNeg,
    BitwiseAnd_PosPos, BitwiseOr_NegNeg, BitwiseOr_PosNeg, BitwiseOr_PosPos, BitwiseXor_NegNeg, BitwiseXor_PosNeg,
    BitwiseXor_PosPos, Compare, Digits, DivideResultLength, DivideSmall, FromStringAccumulator, LeftShift,
    ModuloResultLength, ModuloSmall, MultiplyResultLength, MultiplySmall, Processor, RWDigits, RightShift,
    RightShiftState, RightShift_ResultLength, SubtractOne, SubtractSigned, SubtractSignedResultLength, Subtract_Digits,
    status,
};
use crate::src::bigint::tostring::ToStringResultLength;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, AllocationType, ReleaseStoreTag, ShouldThrow, allocation_type, kBitsPerByte,
    kMaxInt, kMaxUInt32, kMinInt, kReleaseStore, kSystemPointerSize, kThrowOnError, to_primitive_hint,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::bits::CountLeadingZeros_usize_64;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Number, Handle, direct_handle_Smi, indirect_handle_Isolate_ptr,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::numbers::conversions::{DoubleToInteger, StringToBigInt};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsBigInt, IsJSReceiver, IsString};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{ComparisonResult, Object, comparison_result};
use crate::src::objects::oddball::IsBoolean;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString, String_};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::UnalignedValueMember;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutableBigInt {
    pub base: FreshlyAllocatedBigInt,
}

impl MutableBigInt {
    #[inline]
    pub unsafe fn Zero_Isolate(isolate: *mut Isolate, allocation: AllocationType) -> Handle<BigInt> {
        // TODO(jkummerow): Consider caching a canonical zero-BigInt.
        Self::MakeImmutable_Handle_MutableBigInt_301(Self::New_Isolate(isolate, 0, allocation).ToHandleChecked())
    }

    #[inline]
    pub unsafe fn Zero_LocalIsolate(isolate: *mut LocalIsolate, allocation: AllocationType) -> Handle<BigInt> {
        // TODO(jkummerow): Consider caching a canonical zero-BigInt.
        Self::MakeImmutable_Handle_MutableBigInt_301(Self::New_LocalIsolate(isolate, 0, allocation).ToHandleChecked())
    }
}

pub type MutableBigInt_Rounding = u32;
impl MutableBigInt {
    pub const kRoundDown: MutableBigInt_Rounding = 0;
    pub const kTie: MutableBigInt_Rounding = 1;
    pub const kRoundUp: MutableBigInt_Rounding = 2;

    #[inline]
    pub unsafe fn digit_ismax(x: usize) -> bool { !x == 0 }

    #[inline]
    pub unsafe fn set_sign(this: *mut Self, new_sign: bool) {
        <__Cr___atomic_base_65f19<u32>>::store(
            &raw mut (*this).base.base.bitfield_.base.base,
            BitField_bool_0_1::update_u32_bool::<{ BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).base.base.bitfield_.base.base,
                    memory_order_relaxed,
                ),
                new_sign,
            ),
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, new_length: u32, p2: ReleaseStoreTag) {
        <__Cr___atomic_base_65f19<u32>>::store(
            &raw mut (*this).base.base.bitfield_.base.base,
            BitField_u32_8_24::update_u32_u32::<
                { base_kMask_65ab0 },
                { BitField_u32_8_24::base_kMax_8e25a },
                { base_kShift_20d63 },
            >(
                <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).base.base.bitfield_.base.base,
                    memory_order_relaxed,
                ),
                new_length,
            ),
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn initialize_bitfield(this: *mut Self, sign: bool, length: u32) {
        <__Cr___atomic_base_65f19<u32>>::store(
            &raw mut (*this).base.base.bitfield_.base.base,
            BitField_u32_8_24::base_encode_u32_83011::<{ BitField_u32_8_24::base_kMax_8e25a }, { base_kShift_20d63 }>(
                length,
            ) | BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(sign),
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn set_digit(this: *mut Self, n: u32, value: usize) {
        <UnalignedValueMember<usize>>::set_value(
            (BigIntBase::raw_digits(&raw mut (*this).base.base) as *mut UnalignedValueMember<usize>).offset(n as isize),
            value,
        );
    }
}

impl BigIntBase {
    pub unsafe fn digits(this: *const Self) -> Digits {
        Digits::bigint_new_usize_ptr_u32_edd9a(Self::raw_digits_const(this) as *const usize, Self::length(this))
    }
}

impl MutableBigInt {
    pub unsafe fn rw_digits(this: *mut Self) -> RWDigits {
        RWDigits::new(
            BigIntBase::raw_digits(&raw mut (*this).base.base) as *mut usize,
            BigIntBase::length(&raw const (*this).base.base),
        )
    }
}

pub unsafe fn ThrowBigIntTooBig<T: Copy>(isolate: *mut Isolate) -> MaybeHandle<T> {
    // If the result of a BigInt computation is truncated to 64 bit, Turbofan
    // can sometimes truncate intermediate results already, which can prevent
    // those from exceeding the maximum length, effectively preventing a
    // RangeError from being thrown. As this is a performance optimization, this
    // behavior is accepted. To prevent the correctness fuzzer from detecting this
    // difference, we crash the program.
    if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
        FatalNoSecurityImpact(c"Aborting on invalid BigInt length".as_ptr(), rt::va!());
    }
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError(Isolate::factory(isolate), message_template::kBigIntTooBig)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    MaybeHandle::<T>::new_NullMaybeType(kNullMaybe)
}

pub unsafe fn ThrowBigIntTooBig_MutableBigInt_LocalIsolate(isolate: *mut LocalIsolate) -> MaybeHandle<MutableBigInt> {
    // If the result of a BigInt computation is truncated to 64 bit, Turbofan
    // can sometimes truncate intermediate results already, which can prevent
    // those from exceeding the maximum length, effectively preventing a
    // RangeError from being thrown. As this is a performance optimization, this
    // behavior is accepted. To prevent the correctness fuzzer from detecting this
    // difference, we crash the program.
    if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
        FatalNoSecurityImpact(c"Aborting on invalid BigInt length".as_ptr(), rt::va!());
    }
    LocalIsolate::Throw(
        isolate,
        LocalFactory::NewRangeError(LocalIsolate::factory(isolate), message_template::kBigIntTooBig)
            .internal_op_deref_const_1a7e3(),
    );
    MaybeHandle::<MutableBigInt>::new_NullMaybeType(kNullMaybe)
}

impl MutableBigInt {
    /// Allocation helpers.
    pub unsafe fn New_Isolate(isolate: *mut Isolate, length: u32, allocation: AllocationType) -> MaybeHandle<Self> {
        if length > BigIntBase::kMaxLength {
            return ThrowBigIntTooBig::<Self>(isolate);
        }
        let result = internal_Cast_T_SourceLocation_520_d4b93::<FreshlyAllocatedBigInt, Self>(
            FactoryBase::<Factory>::internal_NewBigInt_u32_AllocationType_cc592(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                allocation,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::initialize_bitfield(result.internal_op_arrow_const_e867b().op_arrow(), false, length);
        MaybeHandle::<Self>::new_T_39::<Self>(result)
    }

    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        length: u32,
        allocation: AllocationType,
    ) -> MaybeHandle<Self> {
        if length > BigIntBase::kMaxLength {
            return ThrowBigIntTooBig_MutableBigInt_LocalIsolate(isolate);
        }
        let result = internal_Cast_T_SourceLocation_520_d4b93::<FreshlyAllocatedBigInt, Self>(
            FactoryBase::<LocalFactory>::internal_NewBigInt_u32_AllocationType_1bf9a(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                length,
                allocation,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::initialize_bitfield(result.internal_op_arrow_const_e867b().op_arrow(), false, length);
        MaybeHandle::<Self>::new_T_39::<Self>(result)
    }

    pub unsafe fn NewFromInt(isolate: *mut Isolate, value: i32) -> Handle<BigInt> {
        if value == 0 {
            return Self::Zero_Isolate(isolate, allocation_type::kYoung);
        }
        let result = internal_Cast_T_SourceLocation_520_d4b93::<FreshlyAllocatedBigInt, Self>(
            FactoryBase::<Factory>::internal_NewBigInt_u32_AllocationType_cc592(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1,
                allocation_type::kYoung,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let sign = value < 0;
        Self::initialize_bitfield(result.internal_op_arrow_const_e867b().op_arrow(), sign, 1);
        if !sign {
            Self::set_digit(result.internal_op_arrow_const_e867b().op_arrow(), 0, value as usize);
        } else if value == kMinInt {
            const { assert!(kMinInt == i32::MIN) };
            Self::set_digit(result.internal_op_arrow_const_e867b().op_arrow(), 0, kMaxInt as usize + 1);
        } else {
            Self::set_digit(result.internal_op_arrow_const_e867b().op_arrow(), 0, value.wrapping_neg() as usize);
        }
        Self::MakeImmutable_Handle_MutableBigInt_301(result)
    }

    pub unsafe fn NewFromDouble(isolate: *mut Isolate, value: f64) -> Handle<BigInt> {
        if value == 0.0 {
            return Self::Zero_Isolate(isolate, allocation_type::kYoung);
        }
        let sign = value < 0.0; // -0 was already handled above.
        let double_bits = base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const value);
        let raw_exponent = double_bits.wrapping_shr(Double::kPhysicalSignificandSize as u32) as i32 & 0x7FF;
        let exponent = raw_exponent.wrapping_sub(0x3FF) as u32;
        let digits = (exponent / BigIntBase::kDigitBits).wrapping_add(1);
        let result = internal_Cast_T_SourceLocation_520_d4b93::<FreshlyAllocatedBigInt, Self>(
            FactoryBase::<Factory>::internal_NewBigInt_u32_AllocationType_cc592(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                digits,
                allocation_type::kYoung,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::initialize_bitfield(result.internal_op_arrow_const_e867b().op_arrow(), sign, digits);
        // We construct a BigInt from the double {value} by shifting its mantissa
        // according to its exponent and mapping the bit pattern onto digits.
        //
        //               <----------- bitlength = exponent + 1 ----------->
        //                <----- 52 ------> <------ trailing zeroes ------>
        // mantissa:     1yyyyyyyyyyyyyyyyy 0000000000000000000000000000000
        // digits:    0001xxxx xxxxxxxx xxxxxxxx xxxxxxxx xxxxxxxx xxxxxxxx
        //                <-->          <------>
        //          msd_topbit         kDigitBits
        //
        let mut mantissa = (double_bits & Double::kSignificandMask) | Double::kHiddenBit;
        let kMantissaTopBit = (Double::kSignificandSize - 1) as u32; // 0-indexed.
        // 0-indexed position of most significant bit in the most significant digit.
        let msd_topbit = exponent % BigIntBase::kDigitBits;
        // Number of unused bits in {mantissa}. We'll keep them shifted to the
        // left (i.e. most significant part) of the underlying uint64_t.
        let mut remaining_mantissa_bits: u32 = 0;
        // Next digit under construction.
        // First, build the MSD by shifting the mantissa appropriately.
        let mut digit: usize;
        if msd_topbit < kMantissaTopBit {
            remaining_mantissa_bits = kMantissaTopBit.wrapping_sub(msd_topbit);
            digit = mantissa.wrapping_shr(remaining_mantissa_bits);
            mantissa = mantissa.wrapping_shl(64u32.wrapping_sub(remaining_mantissa_bits));
        } else {
            digit = mantissa.wrapping_shl(msd_topbit.wrapping_sub(kMantissaTopBit));
            mantissa = 0;
        }
        Self::set_digit(result.internal_op_arrow_const_e867b().op_arrow(), digits.wrapping_sub(1), digit);
        // Then fill in the rest of the digits.
        const { assert!(BigIntBase::kMaxLength < kMaxInt as u32) };
        let mut digit_index = digits.wrapping_sub(2) as i32;
        while digit_index >= 0 {
            if remaining_mantissa_bits > 0 {
                remaining_mantissa_bits = remaining_mantissa_bits.wrapping_sub(BigIntBase::kDigitBits);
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
            Self::set_digit(result.internal_op_arrow_const_e867b().op_arrow(), digit_index as u32, digit);
            digit_index = digit_index.wrapping_sub(1);
        }
        Self::MakeImmutable_Handle_MutableBigInt_301(result)
    }

    pub unsafe fn Copy_(isolate: *mut Isolate, source: DirectHandle<BigIntBase>) -> Handle<Self> {
        let length = BigIntBase::length(source.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // Allocating a BigInt of the same length as an existing BigInt cannot throw.
        let result = Self::New_Isolate(isolate, length, allocation_type::kYoung).ToHandleChecked();
        rt::memcpy(
            BigIntBase::raw_digits(result.internal_op_arrow_const_e867b().op_arrow() as *mut BigIntBase)
                as *mut rt::c_void,
            BigIntBase::raw_digits(source.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *const rt::c_void,
            length.wrapping_mul(BigIntBase::kDigitSize) as usize,
        );
        result
    }

    pub unsafe fn InitializeDigits(this: *mut Self, length: u32, value: u8) {
        rt::memset(
            BigIntBase::raw_digits(&raw mut (*this).base.base) as *mut rt::c_void,
            value as i32,
            length.wrapping_mul(BigIntBase::kDigitSize) as usize,
        );
    }

    /// Bottleneck for converting MutableBigInts to BigInts.
    pub unsafe fn MakeImmutable(maybe: MaybeHandle<Self>) -> MaybeHandle<BigInt> {
        let mut result = Handle::<Self>::new();
        if !maybe.internal_ToHandle_T_const_64_1503d(&raw mut result) {
            return MaybeHandle::<BigInt>::new();
        }
        MaybeHandle::<BigInt>::new_T_39::<BigInt>(Self::MakeImmutable_Handle_MutableBigInt_301(result))
    }

    pub unsafe fn MakeImmutable_Handle_MutableBigInt_301(result: Handle<Self>) -> Handle<BigInt> {
        Self::Canonicalize(result.internal_op_deref_const_a21ff());
        internal_Cast_T_SourceLocation_520_d4b93::<Self, BigInt>(result, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn MakeImmutable_Handle_MutableBigInt_u32_usize(
        result: Handle<Self>,
        length: u32,
        top_digit: usize,
    ) -> Handle<BigInt> {
        if top_digit == 0 {
            Self::CanonicalizeSlow(result.internal_op_deref_const_a21ff(), length);
        }
        internal_Cast_T_SourceLocation_520_d4b93::<Self, BigInt>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline(never)]
    pub unsafe fn CanonicalizeSlow(result: internal_Tagged_c3d49<Self>, old_length: u32) {
        let mut new_length = old_length;
        if new_length > 0 {
            new_length = new_length.wrapping_sub(1);
            while new_length > 0
                && BigIntBase::digit(result.op_arrow() as *const BigIntBase, new_length.wrapping_sub(1)) == 0
            {
                new_length = new_length.wrapping_sub(1);
            }
        }
        let to_trim = old_length.wrapping_sub(new_length);
        if to_trim != 0 {
            let heap = Isolate::heap(Isolate::Current());
            if !HeapLayout::InAnyLargeSpace(result.base) {
                let old_size = BigInt::SizeFor(old_length);
                let new_size = BigInt::SizeFor(new_length);
                Heap::NotifyObjectSizeChange(
                    heap,
                    result.base,
                    old_size as i32,
                    new_size as i32,
                    StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false),
                );
            }
            Self::set_length(result.op_arrow(), new_length, kReleaseStore);
            // Canonicalize -0n.
            if new_length == 0 {
                Self::set_sign(result.op_arrow(), false);
                // TODO(jkummerow): If we cache a canonical 0n, return that here.
            }
        }
        // Callers that don't require trimming must ensure this themselves.
    }

    #[inline(always)]
    pub unsafe fn Canonicalize(result: internal_Tagged_c3d49<Self>) {
        // Check if we need to right-trim any leading zero-digits.
        let old_length = BigIntBase::length(result.op_arrow() as *const BigIntBase);
        if old_length > 0 && BigIntBase::digit(result.op_arrow() as *const BigIntBase, old_length.wrapping_sub(1)) != 0
        {
            return;
        }
        Self::CanonicalizeSlow(result, old_length);
    }

    #[inline(always)]
    pub unsafe fn Canonicalize_u32(result: internal_Tagged_c3d49<Self>, length: u32, top_digit: usize) {
        if top_digit != 0 {
            return;
        }
        Self::CanonicalizeSlow(result, length);
    }
}

impl BigInt {
    /// Special functions for StringToBigIntHelper:
    pub unsafe fn Zero_Isolate(isolate: *mut Isolate, allocation: AllocationType) -> Handle<Self> {
        MutableBigInt::Zero_Isolate(isolate, allocation)
    }

    pub unsafe fn Zero_LocalIsolate(isolate: *mut LocalIsolate, allocation: AllocationType) -> Handle<Self> {
        MutableBigInt::Zero_LocalIsolate(isolate, allocation)
    }

    /// Implementation of the Spec methods, see:
    /// https://tc39.es/proposal-bigint/#sec-numeric-types
    /// Sections 1.1.1 through 1.1.19.
    pub unsafe fn UnaryMinus(isolate: *mut Isolate, x: DirectHandle<Self>) -> Handle<Self> {
        // Special case: There is no -0n.
        if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return indirect_handle_Isolate_ptr::<Self>(x, isolate);
        }
        let result = MutableBigInt::Copy_(isolate, DirectHandle::<BigIntBase>::new_T_669::<Self>(x));
        MutableBigInt::set_sign(
            result.internal_op_arrow_const_e867b().op_arrow(),
            !BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
        );
        MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result)
    }

    pub unsafe fn BitwiseNot(isolate: *mut Isolate, x: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        let result: MaybeHandle<MutableBigInt> =
            if BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
                // ~(-x) == ~(~(x-1)) == x-1
                MaybeHandle::<MutableBigInt>::new_T_39::<MutableBigInt>(MutableBigInt::AbsoluteSubOne(
                    isolate,
                    DirectHandle::<BigIntBase>::new_T_669::<Self>(x),
                ))
            } else {
                // ~x == -x-1 == -(x+1)
                MutableBigInt::AbsoluteAddOne(
                    isolate,
                    DirectHandle::<BigIntBase>::new_T_669::<Self>(x),
                    true,
                    <internal_Tagged_c3d49<MutableBigInt>>::new(),
                )
            };
        MaybeDirectHandle::<Self>::internal_new_T_271_1b3f5(MutableBigInt::MakeImmutable(result))
    }

    pub unsafe fn Exponentiate(
        isolate: *mut Isolate,
        base: DirectHandle<Self>,
        exponent: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If exponent is < 0, throw a RangeError exception.
        if BigIntBase::sign(exponent.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate),
                        message_template::kMustBePositive,
                        Factory::NewStringFromStaticChars::<9>(
                            Isolate::factory(isolate),
                            c"Exponent".as_ptr() as *const [i8; 9],
                            allocation_type::kYoung,
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 2. If base is 0n and exponent is 0n, return 1n.
        if BigIntBase::is_zero(exponent.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return MaybeDirectHandle::<Self>::new_T_263::<Self>(MutableBigInt::NewFromInt(isolate, 1));
        }
        // 3. Return a BigInt representing the mathematical value of base raised
        //    to the power exponent.
        if BigIntBase::is_zero(base.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(base);
        }
        if BigIntBase::length(base.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) == 1
            && BigIntBase::digit(base.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase, 0)
                == 1
        {
            // (-1) ** even_number == 1.
            if BigIntBase::sign(base.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase)
                && (BigIntBase::digit(
                    exponent.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase,
                    0,
                ) & 1)
                    == 0
            {
                return MaybeDirectHandle::<Self>::new_T_263::<Self>(Self::UnaryMinus(isolate, base));
            }
            // (-1) ** odd_number == -1; 1 ** anything == 1.
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(base);
        }
        // For all bases >= 2, very large exponents would lead to unrepresentable
        // results.
        const { assert!((BigIntBase::kMaxBits as usize) < usize::MAX) };
        if BigIntBase::length(exponent.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) > 1 {
            return MaybeDirectHandle::<Self>::internal_new_T_271_1b3f5(ThrowBigIntTooBig::<Self>(isolate));
        }
        let exp_value =
            BigIntBase::digit(exponent.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase, 0);
        if exp_value == 1 {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(base);
        }
        if exp_value >= BigIntBase::kMaxBits as usize {
            return MaybeDirectHandle::<Self>::internal_new_T_271_1b3f5(ThrowBigIntTooBig::<Self>(isolate));
        }
        const { assert!(BigIntBase::kMaxBits <= kMaxUInt32) };
        let mut n = exp_value as u32;
        if BigIntBase::length(base.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) == 1
            && BigIntBase::digit(base.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase, 0)
                == 2
        {
            // Fast path for 2^n.
            let needed_digits: u32 = 1u32.wrapping_add(n / BigIntBase::kDigitBits);
            let mut result = Handle::<MutableBigInt>::new();
            if !MutableBigInt::New_Isolate(isolate, needed_digits, allocation_type::kYoung)
                .internal_ToHandle_T_const_64_1503d(&raw mut result)
            {
                return MaybeDirectHandle::<Self>::new();
            }
            MutableBigInt::InitializeDigits(result.internal_op_arrow_const_e867b().op_arrow(), needed_digits, 0);
            // All bits are zero. Now set the n-th bit.
            let msd: usize = 1usize.wrapping_shl(n % BigIntBase::kDigitBits);
            MutableBigInt::set_digit(
                result.internal_op_arrow_const_e867b().op_arrow(),
                needed_digits.wrapping_sub(1),
                msd,
            );
            // Result is negative for odd powers of -2n.
            if BigIntBase::sign(base.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
                MutableBigInt::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), (n & 1) != 0);
            }
            return MaybeDirectHandle::<Self>::new_T_263::<Self>(
                MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result),
            );
        }
        let mut result = DirectHandle::<Self>::new();
        let mut running_square = base;
        // This implicitly sets the result's sign correctly.
        if (n & 1) != 0 {
            result = base;
        }
        n >>= 1;
        while n != 0 {
            let mut maybe_result = MaybeDirectHandle::<Self>::internal_new_T_271_1b3f5(Self::Multiply(
                isolate,
                running_square,
                running_square,
            ));
            if !maybe_result.internal_ToHandle_T_const_282_87837(&raw mut running_square) {
                return maybe_result;
            }
            if (n & 1) != 0 {
                if result.is_null() {
                    result = running_square;
                } else {
                    maybe_result = MaybeDirectHandle::<Self>::internal_new_T_271_1b3f5(Self::Multiply(
                        isolate,
                        result,
                        running_square,
                    ));
                    if !maybe_result.internal_ToHandle_T_const_282_87837(&raw mut result) {
                        return maybe_result;
                    }
                }
            }
            n >>= 1;
        }
        MaybeDirectHandle::<Self>::new_T_259::<Self>(result)
    }

    pub unsafe fn Multiply(isolate: *mut Isolate, x: DirectHandle<Self>, y: DirectHandle<Self>) -> MaybeHandle<Self> {
        if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return MaybeHandle::<Self>::new_T_39::<Self>(indirect_handle_Isolate_ptr::<Self>(x, isolate));
        }
        if BigIntBase::is_zero(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return MaybeHandle::<Self>::new_T_39::<Self>(indirect_handle_Isolate_ptr::<Self>(y, isolate));
        }
        let result_length = MultiplyResultLength(
            BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            BigIntBase::digits(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
        );
        let mut result = Handle::<MutableBigInt>::new();
        if !MutableBigInt::New_Isolate(isolate, result_length, allocation_type::kYoung)
            .internal_ToHandle_T_const_64_1503d(&raw mut result)
        {
            return MaybeHandle::<Self>::new();
        }
        let mut X = BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let mut Y = BigIntBase::digits(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let mut Z = MutableBigInt::rw_digits(result.internal_op_arrow_const_e867b().op_arrow());
        let result_sign = BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase)
            != BigIntBase::sign(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let mut parts = MultiplySmall(&raw mut Z, &raw mut X, &raw mut Y);
        let success = __Cr_get_T_610_8d36b::<bool, usize>(&raw mut parts);
        let top_digit = __Cr_get_T_610_04e97::<bool, usize>(&raw mut parts);
        if *success {
            MutableBigInt::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), result_sign);
            return MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_u32_usize(
                result,
                Digits::len(&raw mut Z.base),
                *top_digit,
            ));
        }
        let status = Processor::MultiplyLarge(Isolate::bigint_processor(isolate), &raw mut Z, &raw mut X, &raw mut Y);
        if status == status::kInterrupted {
            Isolate::TerminateExecution(isolate);
            return MaybeHandle::<Self>::new();
        }
        MutableBigInt::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), result_sign);
        MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result))
    }

    pub unsafe fn Divide(isolate: *mut Isolate, x: DirectHandle<Self>, y: DirectHandle<Self>) -> MaybeHandle<Self> {
        // 1. If y is 0n, throw a RangeError exception.
        if BigIntBase::is_zero(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kBigIntDivZero)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 2. Let quotient be the mathematical value of x divided by y.
        // 3. Return a BigInt representing quotient rounded towards 0 to the next
        //    integral value.
        if Compare(
            BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            BigIntBase::digits(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
        ) < 0
        {
            return MaybeHandle::<Self>::new_T_39::<Self>(Self::Zero_Isolate(isolate, allocation_type::kYoung));
        }
        let result_sign = BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase)
            != BigIntBase::sign(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        if BigIntBase::length(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) == 1
            && BigIntBase::digit(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase, 0) == 1
        {
            return MaybeHandle::<Self>::new_T_39::<Self>(
                if result_sign
                    == BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase)
                {
                    indirect_handle_Isolate_ptr::<Self>(x, isolate)
                } else {
                    Self::UnaryMinus(isolate, x)
                },
            );
        }
        let mut quotient = Handle::<MutableBigInt>::new();
        let result_length = DivideResultLength(
            BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            BigIntBase::digits(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
        );
        if !MutableBigInt::New_Isolate(isolate, result_length, allocation_type::kYoung)
            .internal_ToHandle_T_const_64_1503d(&raw mut quotient)
        {
            return MaybeHandle::<Self>::new();
        }
        let mut X = BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let mut Y = BigIntBase::digits(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let mut Z = MutableBigInt::rw_digits(quotient.internal_op_arrow_const_e867b().op_arrow());
        let mut parts = DivideSmall(&raw mut Z, X, &raw mut Y);
        let success = __Cr_get_T_610_8d36b::<bool, usize>(&raw mut parts);
        let top_digit = __Cr_get_T_610_04e97::<bool, usize>(&raw mut parts);
        if *success {
            MutableBigInt::set_sign(quotient.internal_op_arrow_const_e867b().op_arrow(), result_sign);
            return MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_u32_usize(
                quotient,
                Digits::len(&raw mut Z.base),
                *top_digit,
            ));
        }
        let status = Processor::DivideLarge(Isolate::bigint_processor(isolate), &raw mut Z, &raw mut X, &raw mut Y);
        if status == status::kInterrupted {
            Isolate::TerminateExecution(isolate);
            return MaybeHandle::<Self>::new();
        }
        MutableBigInt::set_sign(quotient.internal_op_arrow_const_e867b().op_arrow(), result_sign);
        MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(quotient))
    }

    pub unsafe fn Remainder(isolate: *mut Isolate, x: DirectHandle<Self>, y: DirectHandle<Self>) -> MaybeHandle<Self> {
        // 1. If y is 0n, throw a RangeError exception.
        if BigIntBase::is_zero(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kBigIntDivZero)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 2. Return the BigInt representing x modulo y.
        // See https://github.com/tc39/proposal-bigint/issues/84 though.
        if Compare(
            BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            BigIntBase::digits(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
        ) < 0
        {
            return MaybeHandle::<Self>::new_T_39::<Self>(indirect_handle_Isolate_ptr::<Self>(x, isolate));
        }
        if BigIntBase::length(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) == 1
            && BigIntBase::digit(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase, 0) == 1
        {
            return MaybeHandle::<Self>::new_T_39::<Self>(Self::Zero_Isolate(isolate, allocation_type::kYoung));
        }
        let mut remainder = Handle::<MutableBigInt>::new();
        let result_length = ModuloResultLength(BigIntBase::digits(
            y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase,
        ));
        if !MutableBigInt::New_Isolate(isolate, result_length, allocation_type::kYoung)
            .internal_ToHandle_T_const_64_1503d(&raw mut remainder)
        {
            return MaybeHandle::<Self>::new();
        }
        let mut X = BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let mut Y = BigIntBase::digits(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let mut Z = MutableBigInt::rw_digits(remainder.internal_op_arrow_const_e867b().op_arrow());
        let mut parts = ModuloSmall(&raw mut Z, &raw mut X, &raw mut Y);
        let success = __Cr_get_T_610_8d36b::<bool, usize>(&raw mut parts);
        let top_digit = __Cr_get_T_610_04e97::<bool, usize>(&raw mut parts);
        if *success {
            MutableBigInt::set_sign(
                remainder.internal_op_arrow_const_e867b().op_arrow(),
                BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            );
            return MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_u32_usize(
                remainder,
                Digits::len(&raw mut Z.base),
                *top_digit,
            ));
        }
        let status = Processor::ModuloLarge(Isolate::bigint_processor(isolate), &raw mut Z, &raw mut X, &raw mut Y);
        if status == status::kInterrupted {
            Isolate::TerminateExecution(isolate);
            return MaybeHandle::<Self>::new();
        }
        MutableBigInt::set_sign(
            remainder.internal_op_arrow_const_e867b().op_arrow(),
            BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
        );
        MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(remainder))
    }

    pub unsafe fn Add(isolate: *mut Isolate, x: DirectHandle<Self>, y: DirectHandle<Self>) -> MaybeHandle<Self> {
        if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return MaybeHandle::<Self>::new_T_39::<Self>(indirect_handle_Isolate_ptr::<Self>(y, isolate));
        }
        if BigIntBase::is_zero(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return MaybeHandle::<Self>::new_T_39::<Self>(indirect_handle_Isolate_ptr::<Self>(x, isolate));
        }
        let xsign = BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let ysign = BigIntBase::sign(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let result_length = AddSignedResultLength(
            BigIntBase::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            BigIntBase::length(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            xsign == ysign,
        );
        let mut result = Handle::<MutableBigInt>::new();
        if !MutableBigInt::New_Isolate(isolate, result_length, allocation_type::kYoung)
            .internal_ToHandle_T_const_64_1503d(&raw mut result)
        {
            // Allocation fails when {result_length} exceeds the max BigInt size.
            return MaybeHandle::<Self>::new();
        }
        let result_sign = AddSigned(
            MutableBigInt::rw_digits(result.internal_op_arrow_const_e867b().op_arrow()),
            BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            xsign,
            BigIntBase::digits(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            ysign,
        );
        MutableBigInt::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), result_sign);
        MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result))
    }

    pub unsafe fn Subtract(isolate: *mut Isolate, x: DirectHandle<Self>, y: DirectHandle<Self>) -> MaybeHandle<Self> {
        if BigIntBase::is_zero(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return MaybeHandle::<Self>::new_T_39::<Self>(indirect_handle_Isolate_ptr::<Self>(x, isolate));
        }
        if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return MaybeHandle::<Self>::new_T_39::<Self>(Self::UnaryMinus(isolate, y));
        }
        let xsign = BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let ysign = BigIntBase::sign(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let result_length = SubtractSignedResultLength(
            BigIntBase::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            BigIntBase::length(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            xsign == ysign,
        );
        let mut result = Handle::<MutableBigInt>::new();
        if !MutableBigInt::New_Isolate(isolate, result_length, allocation_type::kYoung)
            .internal_ToHandle_T_const_64_1503d(&raw mut result)
        {
            // Allocation fails when {result_length} exceeds the max BigInt size.
            return MaybeHandle::<Self>::new();
        }
        let result_sign = SubtractSigned(
            MutableBigInt::rw_digits(result.internal_op_arrow_const_e867b().op_arrow()),
            BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            xsign,
            BigIntBase::digits(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            ysign,
        );
        MutableBigInt::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), result_sign);
        MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result))
    }
}

/// Produces comparison result for {left_negative} == sign(x) != sign(y).
pub unsafe fn UnequalSign(left_negative: bool) -> ComparisonResult {
    if left_negative { comparison_result::kLessThan } else { comparison_result::kGreaterThan }
}

/// Produces result for |x| > |y|, with {both_negative} == sign(x) == sign(y);
pub unsafe fn AbsoluteGreater(both_negative: bool) -> ComparisonResult {
    if both_negative { comparison_result::kLessThan } else { comparison_result::kGreaterThan }
}

/// Produces result for |x| < |y|, with {both_negative} == sign(x) == sign(y).
pub unsafe fn AbsoluteLess(both_negative: bool) -> ComparisonResult {
    if both_negative { comparison_result::kGreaterThan } else { comparison_result::kLessThan }
}

impl BigInt {
    /// More convenient version of "bool LessThan(x, y)".
    /// (Never returns kUndefined.)
    pub unsafe fn CompareToBigInt(x: DirectHandle<Self>, y: DirectHandle<Self>) -> ComparisonResult {
        let x_sign = BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        if x_sign != BigIntBase::sign(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return UnequalSign(x_sign);
        }
        let result = Compare(
            BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            BigIntBase::digits(y.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
        );
        if result > 0 {
            return AbsoluteGreater(x_sign);
        }
        if result < 0 {
            return AbsoluteLess(x_sign);
        }
        comparison_result::kEqual
    }

    pub unsafe fn EqualToBigInt(x: internal_Tagged_c3d49<Self>, y: internal_Tagged_c3d49<Self>) -> bool {
        if BigIntBase::sign(x.op_arrow() as *const BigIntBase) != BigIntBase::sign(y.op_arrow() as *const BigIntBase) {
            return false;
        }
        if BigIntBase::length(x.op_arrow() as *const BigIntBase)
            != BigIntBase::length(y.op_arrow() as *const BigIntBase)
        {
            return false;
        }
        let mut i: u32 = 0;
        while i < BigIntBase::length(x.op_arrow() as *const BigIntBase) {
            if BigIntBase::digit(x.op_arrow() as *const BigIntBase, i)
                != BigIntBase::digit(y.op_arrow() as *const BigIntBase, i)
            {
                return false;
            }
            i = i.wrapping_add(1);
        }
        true
    }

    /// Other parts of the public interface.
    pub unsafe fn Increment(isolate: *mut Isolate, x: DirectHandle<Self>) -> MaybeHandle<Self> {
        if BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            let result = MutableBigInt::AbsoluteSubOne(isolate, DirectHandle::<BigIntBase>::new_T_669::<Self>(x));
            MutableBigInt::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), true);
            MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result))
        } else {
            MutableBigInt::MakeImmutable(MutableBigInt::AbsoluteAddOne(
                isolate,
                DirectHandle::<BigIntBase>::new_T_669::<Self>(x),
                false,
                <internal_Tagged_c3d49<MutableBigInt>>::new(),
            ))
        }
    }

    pub unsafe fn Decrement(isolate: *mut Isolate, x: DirectHandle<Self>) -> MaybeHandle<Self> {
        let result: MaybeHandle<MutableBigInt> =
            if BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
                MutableBigInt::AbsoluteAddOne(
                    isolate,
                    DirectHandle::<BigIntBase>::new_T_669::<Self>(x),
                    true,
                    <internal_Tagged_c3d49<MutableBigInt>>::new(),
                )
            } else if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase)
            {
                // TODO(jkummerow): Consider caching a canonical -1n BigInt.
                return MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::NewFromInt(isolate, -1));
            } else {
                MaybeHandle::<MutableBigInt>::new_T_39::<MutableBigInt>(MutableBigInt::AbsoluteSubOne(
                    isolate,
                    DirectHandle::<BigIntBase>::new_T_669::<Self>(x),
                ))
            };
        MutableBigInt::MakeImmutable(result)
    }

    pub unsafe fn CompareToString(
        isolate: *mut Isolate,
        x: DirectHandle<Self>,
        y: DirectHandle<String_>,
    ) -> Maybe<i32> {
        // a. Let ny be StringToBigInt(y);
        let maybe_ny = MaybeDirectHandle::<Self>::internal_new_T_271_1b3f5(StringToBigInt(isolate, y));
        // b. If ny is NaN, return undefined.
        let mut ny = DirectHandle::<Self>::new();
        if !maybe_ny.internal_ToHandle_T_const_282_87837(&raw mut ny) {
            if Isolate::has_exception(isolate) {
                return v8_Nothing_135_38e2d();
            } else {
                return v8_Just_T_148_b0ff5::<ComparisonResult>(comparison_result::kUndefined);
            }
        }
        // c. Return BigInt::lessThan(x, ny).
        v8_Just_T_148_b0ff5::<ComparisonResult>(Self::CompareToBigInt(x, ny))
    }

    pub unsafe fn EqualToString(isolate: *mut Isolate, x: DirectHandle<Self>, y: DirectHandle<String_>) -> Maybe<bool> {
        // a. Let n be StringToBigInt(y).
        let maybe_n = MaybeDirectHandle::<Self>::internal_new_T_271_1b3f5(StringToBigInt(isolate, y));
        // b. If n is NaN, return false.
        let mut n = DirectHandle::<Self>::new();
        if !maybe_n.internal_ToHandle_T_const_282_87837(&raw mut n) {
            if Isolate::has_exception(isolate) {
                return v8_Nothing_135_9b137();
            } else {
                return v8_Just_T_148_b0ff5::<bool>(false);
            }
        }
        // c. Return the result of x == n.
        v8_Just_T_148_b0ff5::<bool>(Self::EqualToBigInt(
            x.internal_op_deref_const_6bcd5(),
            n.internal_op_deref_const_6bcd5(),
        ))
    }

    pub unsafe fn EqualToNumber(x: DirectHandle<Self>, y: DirectHandle<Object>) -> bool {
        // a. If x or y are any of NaN, +∞, or -∞, return false.
        // b. If the mathematical value of x is equal to the mathematical value of y,
        //    return true, otherwise return false.
        if HeapObject::IsSmi_Object(y.internal_op_deref_const_1a7e3()) {
            let value = Smi::ToInt(y.internal_op_deref_const_1a7e3());
            if value == 0 {
                return BigIntBase::is_zero(
                    x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase
                );
            }
            // Any multi-digit BigInt is bigger than a Smi.
            return BigIntBase::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase)
                == 1
                && BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase)
                    == (value < 0)
                && BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase, 0)
                    == abs_i32(value as isize) as usize;
        }
        let value = HeapNumber::value(
            internal_Cast_T_SourceLocation_520_cef79::<Object, HeapNumber>(y, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        );
        Self::CompareToDouble(x, value) == comparison_result::kEqual
    }

    pub unsafe fn CompareToNumber(x: DirectHandle<Self>, y: DirectHandle<Object>) -> ComparisonResult {
        if HeapObject::IsSmi_Object(y.internal_op_deref_const_1a7e3()) {
            let x_sign = BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
            let y_value = Smi::ToInt(y.internal_op_deref_const_1a7e3());
            let y_sign = y_value < 0;
            if x_sign != y_sign {
                return UnequalSign(x_sign);
            }
            if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
                return if y_value == 0 { comparison_result::kEqual } else { comparison_result::kLessThan };
            }
            // Any multi-digit BigInt is bigger than a Smi.
            if BigIntBase::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) > 1 {
                return AbsoluteGreater(x_sign);
            }
            let abs_value = abs_i32(y_value as isize) as usize;
            let x_digit =
                BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase, 0);
            if x_digit > abs_value {
                return AbsoluteGreater(x_sign);
            }
            if x_digit < abs_value {
                return AbsoluteLess(x_sign);
            }
            return comparison_result::kEqual;
        }
        let value = HeapNumber::value(
            internal_Cast_T_SourceLocation_520_cef79::<Object, HeapNumber>(y, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        );
        Self::CompareToDouble(x, value)
    }

    pub unsafe fn CompareToDouble(x: DirectHandle<Self>, y: f64) -> ComparisonResult {
        if isnan_f64(y) {
            return comparison_result::kUndefined;
        }
        if y == f64::INFINITY {
            return comparison_result::kLessThan;
        }
        if y == -f64::INFINITY {
            return comparison_result::kGreaterThan;
        }
        let x_sign = BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        // Note that this is different from the double's sign bit for -0. That's
        // intentional because -0 must be treated like 0.
        let y_sign = y < 0.0;
        if x_sign != y_sign {
            return UnequalSign(x_sign);
        }
        if y == 0.0 {
            return if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase)
            {
                comparison_result::kEqual
            } else {
                comparison_result::kGreaterThan
            };
        }
        if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return comparison_result::kLessThan;
        }
        let double_bits = base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const y);
        let raw_exponent = double_bits.wrapping_shr(Double::kPhysicalSignificandSize as u32) as i32 & 0x7FF;
        let mut mantissa = double_bits & Double::kSignificandMask;
        // Non-finite doubles are handled above.
        let exponent = raw_exponent.wrapping_sub(0x3FF);
        if exponent < 0 {
            // The absolute value of the double is less than 1. Only 0n has an
            // absolute value smaller than that, but we've already covered that case.
            return AbsoluteGreater(x_sign);
        }
        let x_length = BigIntBase::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let x_msd = BigIntBase::digit(
            x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase,
            x_length.wrapping_sub(1),
        );
        let msd_leading_zeros = CountLeadingZeros_usize_64(x_msd);
        let x_bitlength = x_length.wrapping_mul(BigIntBase::kDigitBits).wrapping_sub(msd_leading_zeros);
        let y_bitlength = exponent.wrapping_add(1) as u32;
        if x_bitlength < y_bitlength {
            return AbsoluteLess(x_sign);
        }
        if x_bitlength > y_bitlength {
            return AbsoluteGreater(x_sign);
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
        //              msd_topbit         kDigitBits
        //
        mantissa |= Double::kHiddenBit;
        let kMantissaTopBit: u32 = 52; // 0-indexed.
        // 0-indexed position of {x}'s most significant bit within the {msd}.
        let msd_topbit = (BigIntBase::kDigitBits - 1).wrapping_sub(msd_leading_zeros);
        // Shifted chunk of {mantissa} for comparing with {digit}.
        // Number of unprocessed bits in {mantissa}. We'll keep them shifted to
        // the left (i.e. most significant part) of the underlying uint64_t.
        let mut remaining_mantissa_bits: u32 = 0;
        // First, compare the most significant digit against the beginning of
        // the mantissa.
        let mut compare_mantissa: usize;
        if msd_topbit < kMantissaTopBit {
            remaining_mantissa_bits = kMantissaTopBit.wrapping_sub(msd_topbit);
            compare_mantissa = mantissa.wrapping_shr(remaining_mantissa_bits);
            mantissa = mantissa.wrapping_shl(64u32.wrapping_sub(remaining_mantissa_bits));
        } else {
            compare_mantissa = mantissa.wrapping_shl(msd_topbit.wrapping_sub(kMantissaTopBit));
            mantissa = 0;
        }
        if x_msd > compare_mantissa {
            return AbsoluteGreater(x_sign);
        }
        if x_msd < compare_mantissa {
            return AbsoluteLess(x_sign);
        }
        // Then, compare additional digits against any remaining mantissa bits.
        const { assert!(BigIntBase::kMaxLength < kMaxInt as u32) };
        let mut digit_index = x_length.wrapping_sub(2) as i32;
        while digit_index >= 0 {
            if remaining_mantissa_bits > 0 {
                remaining_mantissa_bits = remaining_mantissa_bits.wrapping_sub(BigIntBase::kDigitBits);
                if size_of::<usize>() != size_of::<usize>() {
                    compare_mantissa = mantissa.wrapping_shr(64 - BigIntBase::kDigitBits);
                    // "& 63" to appease compilers. kDigitBits is 32 here anyway.
                    mantissa = mantissa.wrapping_shl(BigIntBase::kDigitBits & 63);
                } else {
                    compare_mantissa = mantissa;
                    mantissa = 0;
                }
            } else {
                compare_mantissa = 0;
            }
            let digit = BigIntBase::digit(
                x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase,
                digit_index as u32,
            );
            if digit > compare_mantissa {
                return AbsoluteGreater(x_sign);
            }
            if digit < compare_mantissa {
                return AbsoluteLess(x_sign);
            }
            digit_index = digit_index.wrapping_sub(1);
        }
        // Integer parts are equal; check whether {y} has a fractional part.
        if mantissa != 0 {
            return AbsoluteLess(x_sign);
        }
        comparison_result::kEqual
    }
}

pub unsafe fn RightTrimString(
    isolate: *mut Isolate,
    string: DirectHandle<SeqOneByteString>,
    chars_allocated: i32,
    chars_written: i32,
) {
    if chars_written == chars_allocated {
        return;
    }
    let string_size = SeqOneByteString::SizeFor(chars_allocated);
    let needed_size = SeqOneByteString::SizeFor(chars_written);
    if needed_size < string_size && !HeapLayout::InAnyLargeSpace(string.internal_op_deref_const_6bcd5().base) {
        Heap::NotifyObjectSizeChange(
            Isolate::heap(isolate),
            string.internal_op_deref_const_6bcd5().base,
            string_size,
            needed_size,
            StrongAlias::<ClearRecordedSlotsTag, bool>::base_new_T_68e01(false),
        );
    }
    String_::set_length_ReleaseStoreTag(
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut String_,
        chars_written as u32,
        kReleaseStore,
    );
}

impl BigInt {
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        bigint: DirectHandle<Self>,
        radix: i32,
        should_throw: ShouldThrow,
    ) -> MaybeHandle<String_> {
        if BigIntBase::is_zero(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return MaybeHandle::<String_>::new_T_39::<InternalizedString>(
                FactoryBase::<Factory>::internal_zero_string_c9166(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let sign = BigIntBase::sign(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        let chars_allocated: u32;
        let mut chars_written: u32;
        let result: Handle<SeqOneByteString>;
        if BigIntBase::length(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) == 1
            && radix == 10
        {
            // Fast path for the most common case, to avoid call/dispatch overhead.
            // The logic is the same as what the full implementation does below,
            // just inlined and specialized for the preconditions.
            // Microbenchmarks rejoice!
            let mut digit =
                BigIntBase::digit(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase, 0);
            let bit_length = BigIntBase::kDigitBits.wrapping_sub(CountLeadingZeros_usize_64(digit));
            let kShift: u32 = 7;
            // This is Math.log2(10) * (1 << kShift), scaled just far enough to
            // make the computations below always precise (after rounding).
            let kShiftedBitsPerChar: u32 = 425;
            chars_allocated =
                (bit_length.wrapping_shl(kShift) / kShiftedBitsPerChar).wrapping_add(1).wrapping_add(sign as u32);
            result = FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                chars_allocated,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let start = SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc);
            let mut out = start.offset(chars_allocated as isize);
            while digit != 0 {
                out = out.sub(1);
                *out = (b'0' as usize).wrapping_add(digit % 10) as u8;
                digit = digit / 10;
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
            chars_allocated = ToStringResultLength(
                BigIntBase::digits(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
                radix,
                sign,
            );
            if chars_allocated > String_::kMaxLength {
                if should_throw == kThrowOnError {
                    Isolate::Throw(
                        isolate,
                        Factory::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
                } else {
                    return MaybeHandle::<String_>::new();
                }
            }
            result = FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                chars_allocated,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked();
            chars_written = chars_allocated;
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let characters =
                SeqOneByteString::GetChars(result.internal_op_arrow_const_e867b().op_arrow(), no_gc) as *mut i8;
            let mut digits =
                BigIntBase::digits(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
            let status = Processor::ToString(
                Isolate::bigint_processor(isolate),
                characters,
                &raw mut chars_written,
                &raw mut digits,
                radix,
                sign,
            );
            if status == status::kInterrupted {
                Isolate::TerminateExecution(isolate);
                return MaybeHandle::<String_>::new();
            }
        }
        // Right-trim any over-allocation (which can happen due to conservative
        // estimates).
        RightTrimString(
            isolate,
            DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(result),
            chars_allocated as i32,
            chars_written as i32,
        );
        MaybeHandle::<String_>::new_T_39::<SeqOneByteString>(result)
    }

    /// Like the above, but adapted for the needs of producing error messages:
    /// doesn't care about termination requests, and returns a default string
    /// for inputs beyond a relatively low upper bound.
    pub unsafe fn NoSideEffectsToString(isolate: *mut Isolate, bigint: DirectHandle<Self>) -> DirectHandle<String_> {
        if BigIntBase::is_zero(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_zero_string_c9166(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        // The threshold is chosen such that the operation will be fast enough to
        // not need interrupt checks. This function is meant for producing human-
        // readable error messages, so super-long results aren't useful anyway.
        if BigIntBase::length(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) > 100 {
            return DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<22>(
                Isolate::factory(isolate),
                c"<a very large BigInt>".as_ptr() as *const [i8; 22],
                allocation_type::kYoung,
            ));
        }
        let chars_allocated = ToStringResultLength(
            BigIntBase::digits(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            10,
            BigIntBase::sign(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
        );
        let result = DirectHandle::<SeqOneByteString>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                chars_allocated,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
        let mut chars_written = chars_allocated;
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let characters =
            SeqOneByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc) as *mut i8;
        let mut digits =
            BigIntBase::digits(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase);
        // Resetting the budget should be enough to make sure the following ToString()
        // can complete without checking for (termination) interrupt requests.
        Processor::ResetInterruptCheckBudget(Isolate::bigint_processor(isolate));
        Processor::ToString(
            Isolate::bigint_processor(isolate),
            characters,
            &raw mut chars_written,
            &raw mut digits,
            10,
            BigIntBase::sign(bigint.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
        );
        RightTrimString(isolate, result, chars_allocated as i32, chars_written as i32);
        DirectHandle::<String_>::new_T_669::<SeqOneByteString>(result)
    }

    pub unsafe fn FromNumber(isolate: *mut Isolate, number: DirectHandle<Object>) -> MaybeHandle<Self> {
        if HeapObject::IsSmi_Object(number.internal_op_deref_const_1a7e3()) {
            return MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::NewFromInt(
                isolate,
                Smi::ToInt(number.internal_op_deref_const_1a7e3()),
            ));
        }
        let value = HeapNumber::value(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                number.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if !isfinite_f64(value) || DoubleToInteger(value) != value {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_DirectHandle_Object(
                        Isolate::factory(isolate),
                        message_template::kBigIntFromNumber,
                        number,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::NewFromDouble(isolate, value))
    }

    /// ECMAScript's ToBigInt (throws for Number input)
    pub unsafe fn FromObject_DirectHandle(
        isolate: *mut Isolate,
        mut obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        if IsJSReceiver(obj.internal_op_deref_const_1a7e3()) {
            if !JSReceiver::ToPrimitive_DirectHandle(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(obj, SourceLocation::CurrentIfDebug()),
                to_primitive_hint::kNumber,
            )
            .internal_To_T_const_289_0bbc7(&raw mut obj)
            {
                return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        if IsBoolean(obj.internal_op_deref_const_1a7e3()) {
            return MaybeDirectHandle::<Self>::new_T_263::<Self>(MutableBigInt::NewFromInt(
                isolate,
                Object::BooleanValue::<Isolate>(obj.internal_op_deref_const_1a7e3(), isolate) as i32,
            ));
        }
        if IsBigInt(obj.internal_op_deref_const_1a7e3()) {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(internal_Cast_T_SourceLocation_520_cef79::<
                Object,
                Self,
            >(obj, SourceLocation::CurrentIfDebug()));
        }
        if IsString(obj.internal_op_deref_const_1a7e3()) {
            let mut n = DirectHandle::<Self>::new();
            if !StringToBigInt(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(obj, SourceLocation::CurrentIfDebug()),
            )
            .internal_ToHandle_T_const_35_257d1(&raw mut n)
            {
                if Isolate::has_exception(isolate) {
                    return MaybeDirectHandle::<Self>::new();
                } else {
                    let mut str_ = internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let kMaxRenderedLength: u32 = 1000;
                    if String_::length(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > kMaxRenderedLength
                    {
                        let factory = Isolate::factory(isolate);
                        let prefix = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewProperSubString(
                            factory,
                            str_,
                            0,
                            kMaxRenderedLength,
                        ));
                        let ellipsis = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(factory as *mut FactoryBase<Factory>, 1, allocation_type::kYoung, AllocationHint::new()).ToHandleChecked());
                        SeqTwoByteString::SeqTwoByteStringSet(
                            ellipsis.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            0,
                            0x2026,
                        );
                        // TODO(42203211): The cast below should not be necessary. Let's
                        // remove it, when NewConsString is not templatized by the handle
                        // type.
                        str_ = FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(factory as *mut FactoryBase<Factory>, prefix, internal_Cast_T_SourceLocation_520_cef79::<SeqTwoByteString, String_>(ellipsis, SourceLocation::CurrentIfDebug()), allocation_type::kYoung).ToHandleChecked();
                    }
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewSyntaxError_DirectHandle_String_(
                                Isolate::factory(isolate),
                                message_template::kBigIntFromObject,
                                str_,
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
                }
            }
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(n);
        }
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate),
                    message_template::kBigIntFromObject,
                    obj,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe)
    }

    pub unsafe fn FromObject_Handle(isolate: *mut Isolate, mut obj: Handle<Object>) -> MaybeHandle<Self> {
        if IsJSReceiver(obj.internal_op_deref_const_2e33d()) {
            if !JSReceiver::ToPrimitive_Handle(
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, JSReceiver>(obj, SourceLocation::CurrentIfDebug()),
                to_primitive_hint::kNumber,
            )
            .internal_To_T_const_80_722a3(&raw mut obj)
            {
                return MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        if IsBoolean(obj.internal_op_deref_const_2e33d()) {
            return MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::NewFromInt(
                isolate,
                Object::BooleanValue::<Isolate>(obj.internal_op_deref_const_2e33d(), isolate) as i32,
            ));
        }
        if IsBigInt(obj.internal_op_deref_const_2e33d()) {
            return MaybeHandle::<Self>::new_T_39::<Self>(internal_Cast_T_SourceLocation_520_d4b93::<Object, Self>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        if IsString(obj.internal_op_deref_const_2e33d()) {
            let mut n = Handle::<Self>::new();
            if !StringToBigInt(
                isolate,
                DirectHandle::<String_>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    Object,
                    String_,
                >(
                    obj, SourceLocation::CurrentIfDebug()
                )),
            )
            .internal_ToHandle_T_const_64_1503d(&raw mut n)
            {
                if Isolate::has_exception(isolate) {
                    return MaybeHandle::<Self>::new();
                } else {
                    let mut str_ =
                        DirectHandle::<String_>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                            Object,
                            String_,
                        >(
                            obj, SourceLocation::CurrentIfDebug()
                        ));
                    let kMaxRenderedLength: u32 = 1000;
                    if String_::length(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > kMaxRenderedLength
                    {
                        let factory = Isolate::factory(isolate);
                        let prefix = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewProperSubString(
                            factory,
                            str_,
                            0,
                            kMaxRenderedLength,
                        ));
                        let ellipsis = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(factory as *mut FactoryBase<Factory>, 1, allocation_type::kYoung, AllocationHint::new()).ToHandleChecked());
                        SeqTwoByteString::SeqTwoByteStringSet(
                            ellipsis.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            0,
                            0x2026,
                        );
                        // TODO(42203211): The cast below should not be necessary. Let's
                        // remove it, when NewConsString is not templatized by the handle
                        // type.
                        str_ = FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(factory as *mut FactoryBase<Factory>, prefix, internal_Cast_T_SourceLocation_520_cef79::<SeqTwoByteString, String_>(ellipsis, SourceLocation::CurrentIfDebug()), allocation_type::kYoung).ToHandleChecked();
                    }
                    Isolate::Throw(
                        isolate,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewSyntaxError_DirectHandle_String_(
                                Isolate::factory(isolate),
                                message_template::kBigIntFromObject,
                                str_,
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe);
                }
            }
            return MaybeHandle::<Self>::new_T_39::<Self>(n);
        }
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Object(
                    Isolate::factory(isolate),
                    message_template::kBigIntFromObject,
                    obj,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe)
    }

    /// "The Number value for x", see:
    /// https://tc39.es/ecma262/#sec-ecmascript-language-types-number-type
    /// Returns a Smi or HeapNumber.
    pub unsafe fn ToNumber(isolate: *mut Isolate, x: DirectHandle<Self>) -> DirectHandle_Number {
        if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return DirectHandle_Number::new_T_669::<Smi>(direct_handle_Smi(Smi::zero(), isolate));
        }
        if BigIntBase::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) == 1
            && BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase, 0)
                < Smi::kMaxValue as usize
        {
            let mut value =
                BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase, 0)
                    as i32;
            if BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
                value = value.wrapping_neg();
            }
            return DirectHandle_Number::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(value), isolate));
        }
        let result = MutableBigInt::ToDouble(DirectHandle::<BigIntBase>::new_T_669::<Self>(x));
        DirectHandle_Number::internal_new_T_674_84c5b::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            result,
        ))
    }
}

impl MutableBigInt {
    pub unsafe fn ToDouble(x: DirectHandle<BigIntBase>) -> f64 {
        if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return 0.0;
        }
        let x_length = BigIntBase::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let x_msd =
            BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow(), x_length.wrapping_sub(1));
        let msd_leading_zeros = CountLeadingZeros_usize_64(x_msd);
        let x_bitlength = x_length.wrapping_mul(BigIntBase::kDigitBits).wrapping_sub(msd_leading_zeros);
        if x_bitlength > 1024 {
            return if BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                -f64::INFINITY
            } else {
                f64::INFINITY
            };
        }
        let mut exponent = x_bitlength.wrapping_sub(1) as usize;
        // We need the most significant bit shifted to the position of a double's
        // "hidden bit". We also need to hide that MSB, so we shift it out.
        let mut current_digit = x_msd;
        let mut digit_index = x_length.wrapping_sub(1);
        let shift = msd_leading_zeros.wrapping_add(1).wrapping_add(64 - BigIntBase::kDigitBits);
        let mut mantissa: usize = if shift == 64 { 0 } else { current_digit.wrapping_shl(shift) };
        mantissa >>= 12;
        let mut mantissa_bits_unset = shift.wrapping_sub(12) as i32;
        // If not all mantissa bits are defined yet, get more digits as needed.
        if mantissa_bits_unset >= BigIntBase::kDigitBits as i32 && digit_index > 0 {
            digit_index = digit_index.wrapping_sub(1);
            current_digit = BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow(), digit_index);
            mantissa |= current_digit.wrapping_shl((mantissa_bits_unset as u32).wrapping_sub(BigIntBase::kDigitBits));
            mantissa_bits_unset = mantissa_bits_unset.wrapping_sub(BigIntBase::kDigitBits as i32);
        }
        if mantissa_bits_unset > 0 && digit_index > 0 {
            digit_index = digit_index.wrapping_sub(1);
            current_digit = BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow(), digit_index);
            mantissa |= current_digit.wrapping_shr(BigIntBase::kDigitBits.wrapping_sub(mantissa_bits_unset as u32));
            mantissa_bits_unset = mantissa_bits_unset.wrapping_sub(BigIntBase::kDigitBits as i32);
        }
        // If there are unconsumed digits left, we may have to round.
        let rounding = Self::DecideRounding(x, mantissa_bits_unset, digit_index as i32, current_digit);
        if rounding == Self::kRoundUp || (rounding == Self::kTie && (mantissa & 1) == 1) {
            mantissa = mantissa.wrapping_add(1);
            // Incrementing the mantissa can overflow the mantissa bits. In that case
            // the new mantissa will be all zero (plus hidden bit).
            if mantissa.wrapping_shr(Double::kPhysicalSignificandSize as u32) != 0 {
                mantissa = 0;
                exponent = exponent.wrapping_add(1);
                // Incrementing the exponent can overflow too.
                if exponent > 1023 {
                    return if BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                        -f64::INFINITY
                    } else {
                        f64::INFINITY
                    };
                }
            }
        }
        // Assemble the result.
        let sign_bit: usize =
            if BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow()) { 1 << 63 } else { 0 };
        exponent = exponent.wrapping_add(0x3FF).wrapping_shl(Double::kPhysicalSignificandSize as u32);
        let double_bits = sign_bit | exponent | mantissa;
        base_bit_cast_T_144_2b5b3::<usize, f64>(&raw const double_bits)
    }

    /// This is its own function to simplify control flow. The meaning of the
    /// parameters is defined by {ToDouble}'s local variable usage.
    pub unsafe fn DecideRounding(
        x: DirectHandle<BigIntBase>,
        mantissa_bits_unset: i32,
        mut digit_index: i32,
        mut current_digit: usize,
    ) -> MutableBigInt_Rounding {
        if mantissa_bits_unset > 0 {
            return Self::kRoundDown;
        }
        let top_unconsumed_bit: i32 = if mantissa_bits_unset < 0 {
            // There are unconsumed bits in {current_digit}.
            mantissa_bits_unset.wrapping_neg().wrapping_sub(1)
        } else {
            // {current_digit} fit the mantissa exactly; look at the next digit.
            if digit_index == 0 {
                return Self::kRoundDown;
            }
            digit_index = digit_index.wrapping_sub(1);
            current_digit =
                BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow(), digit_index as u32);
            (BigIntBase::kDigitBits - 1) as i32
        };
        // If the most significant remaining bit is 0, round down.
        let mut bitmask: usize = 1usize.wrapping_shl(top_unconsumed_bit as u32);
        if (current_digit & bitmask) == 0 {
            return Self::kRoundDown;
        }
        // If any other remaining bit is set, round up.
        bitmask = bitmask.wrapping_sub(1);
        if (current_digit & bitmask) != 0 {
            return Self::kRoundUp;
        }
        while digit_index > 0 {
            digit_index = digit_index.wrapping_sub(1);
            if BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow(), digit_index as u32) != 0 {
                return Self::kRoundUp;
            }
        }
        Self::kTie
    }

    // Internal helpers.

    /// Internal helpers.
    /// Adds 1 to the absolute value of {x} and sets the result's sign to {sign}.
    /// {result_storage} is optional; if present, it will be used to store the
    /// result, otherwise a new BigInt will be allocated for the result.
    /// {result_storage} and {x} may refer to the same BigInt for in-place
    /// modification.
    pub unsafe fn AbsoluteAddOne(
        isolate: *mut Isolate,
        x: DirectHandle<BigIntBase>,
        sign: bool,
        result_storage: internal_Tagged_c3d49<Self>,
    ) -> MaybeHandle<Self> {
        let input_length = BigIntBase::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // The addition will overflow into a new digit if all existing digits are
        // at maximum.
        let mut will_overflow = true;
        for i in 0..input_length {
            if !Self::digit_ismax(BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i)) {
                will_overflow = false;
                break;
            }
        }
        let result_length = input_length.wrapping_add(will_overflow as u32);
        let mut result = Handle::<Self>::internal_new_T_Isolate_ptr_8d6f3(result_storage, isolate);
        if result_storage.base.is_null() {
            if !Self::New_Isolate(isolate, result_length, allocation_type::kYoung)
                .internal_ToHandle_T_const_64_1503d(&raw mut result)
            {
                return MaybeHandle::<Self>::new();
            }
        }
        if input_length == 0 {
            Self::set_digit(result.internal_op_arrow_const_e867b().op_arrow(), 0, 1);
        } else if input_length == 1 && !will_overflow {
            Self::set_digit(
                result.internal_op_arrow_const_e867b().op_arrow(),
                0,
                BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0).wrapping_add(1),
            );
        } else {
            AddOne(
                Self::rw_digits(result.internal_op_arrow_const_e867b().op_arrow()),
                BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        Self::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), sign);
        MaybeHandle::<Self>::new_T_39::<Self>(result)
    }

    /// Subtracts 1 from the absolute value of {x}. {x} must not be zero.
    pub unsafe fn AbsoluteSubOne(isolate: *mut Isolate, x: DirectHandle<BigIntBase>) -> Handle<Self> {
        let length = BigIntBase::length(x.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let result = Self::New_Isolate(isolate, length, allocation_type::kYoung).ToHandleChecked();
        if length == 1 {
            Self::set_digit(
                result.internal_op_arrow_const_e867b().op_arrow(),
                0,
                BigIntBase::digit(x.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0).wrapping_sub(1),
            );
        } else {
            SubtractOne(
                Self::rw_digits(result.internal_op_arrow_const_e867b().op_arrow()),
                BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        result
    }
}

pub unsafe fn Terminate(isolate: *mut Isolate) { Isolate::TerminateExecution(isolate); }

/// {LocalIsolate} doesn't support interruption or termination.
pub unsafe fn Terminate_LocalIsolate_ptr(isolate: *mut LocalIsolate) { rt::fatal!(V8_Fatal, c"unreachable code") }

impl BigInt {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        accumulator: *mut FromStringAccumulator,
        negative: bool,
        allocation: AllocationType,
    ) -> MaybeHandle<Self> {
        let digits = FromStringAccumulator::ResultLength(accumulator);
        let result = MutableBigInt::New_Isolate(isolate, digits, allocation).ToHandleChecked();
        let status = Processor::FromString(
            Isolate::bigint_processor(isolate),
            MutableBigInt::rw_digits(result.internal_op_arrow_const_e867b().op_arrow()),
            accumulator,
        );
        if status == status::kInterrupted {
            Terminate(isolate);
            return MaybeHandle::<Self>::new();
        }
        if digits > 0 {
            MutableBigInt::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), negative);
        }
        MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result))
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        accumulator: *mut FromStringAccumulator,
        negative: bool,
        allocation: AllocationType,
    ) -> MaybeHandle<Self> {
        let digits = FromStringAccumulator::ResultLength(accumulator);
        let result = MutableBigInt::New_LocalIsolate(isolate, digits, allocation).ToHandleChecked();
        let status = Processor::FromString(
            LocalIsolate::bigint_processor(isolate),
            MutableBigInt::rw_digits(result.internal_op_arrow_const_e867b().op_arrow()),
            accumulator,
        );
        if status == status::kInterrupted {
            Terminate_LocalIsolate_ptr(isolate);
            return MaybeHandle::<Self>::new();
        }
        if digits > 0 {
            MutableBigInt::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), negative);
        }
        MaybeHandle::<Self>::new_T_39::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result))
    }

    /// Special functions for ValueSerializer/ValueDeserializer:
    /// The serialization format MUST NOT CHANGE without updating the format
    /// version in value-serializer.cc!
    pub unsafe fn GetBitfieldForSerialization(this: *const Self) -> u32 {
        // In order to make the serialization format the same on 32/64 bit builds,
        // we convert the length-in-digits to length-in-bytes for serialization.
        // Being able to do this depends on having enough LengthBitsForSerialization:
        const { assert!(BigIntBase::kMaxLength * BigIntBase::kDigitSize <= BitField_u32_1_31::base_kMax_e798b) };
        let bytelength = BigIntBase::length(this as *const BigIntBase).wrapping_mul(BigIntBase::kDigitSize);
        BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(BigIntBase::sign(this as *const BigIntBase))
            | BitField_u32_1_31::base_encode_u32_83011::<{ BitField_u32_1_31::base_kMax_e798b }, { base_kShift_41d33 }>(
                bytelength,
            )
    }

    pub unsafe fn DigitsByteLengthForBitfield(bitfield: u32) -> usize {
        BitField_u32_1_31::base_decode_u32_f0a0f::<{ base_kMask_e2ccc }, { base_kShift_41d33 }>(bitfield) as usize
    }

    /// Serialize the raw digits. {storage_length} is expected to be
    /// {DigitsByteLengthForBitfield(GetBitfieldForSerialization())}.
    /// The serialization format MUST NOT CHANGE without updating the format
    /// version in value-serializer.cc!
    pub unsafe fn SerializeDigits(this: *mut Self, storage: *mut u8, storage_length: usize) {
        let num_digits_to_write = storage_length / BigIntBase::kDigitSize as usize;
        // {storage_length} should have been computed from {length()}.
        rt::memcpy(
            storage as *mut rt::c_void,
            BigIntBase::raw_digits(this as *mut BigIntBase) as *const rt::c_void,
            num_digits_to_write.wrapping_mul(BigIntBase::kDigitSize as usize),
        );
    }

    /// The serialization format MUST NOT CHANGE without updating the format
    /// version in value-serializer.cc!
    pub unsafe fn FromSerializedDigits(
        isolate: *mut Isolate,
        bitfield: u32,
        digits_storage: base_Vector_d161b<u8>,
    ) -> MaybeDirectHandle<Self> {
        let bytelength =
            BitField_u32_1_31::base_decode_u32_f0a0f::<{ base_kMask_e2ccc }, { base_kShift_41d33 }>(bitfield);
        let sign = BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>(bitfield);
        let length = bytelength.wrapping_add(BigIntBase::kDigitSize).wrapping_sub(1) / BigIntBase::kDigitSize; // Round up.
        // There is no -0n. Reject corrupted serialized data.
        if length == 0 && sign == true {
            return MaybeDirectHandle::<Self>::new();
        }
        let result = internal_Cast_T_SourceLocation_520_d4b93::<FreshlyAllocatedBigInt, MutableBigInt>(
            FactoryBase::<Factory>::internal_NewBigInt_u32_AllocationType_cc592(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                allocation_type::kYoung,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MutableBigInt::initialize_bitfield(result.internal_op_arrow_const_e867b().op_arrow(), sign, length);
        let digits = BigIntBase::raw_digits(result.internal_op_arrow_const_e867b().op_arrow() as *mut BigIntBase)
            as *mut UnalignedValueMember<usize>;
        rt::memcpy(digits as *mut rt::c_void, digits_storage.begin() as *const rt::c_void, bytelength as usize);
        let padding_start = (digits as usize).wrapping_add(bytelength as usize) as *mut rt::c_void;
        rt::memset(padding_start, 0i32, length.wrapping_mul(BigIntBase::kDigitSize).wrapping_sub(bytelength) as usize);
        MaybeDirectHandle::<Self>::new_T_263::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result))
    }

    pub unsafe fn AsIntN(isolate: *mut Isolate, n: usize, x: DirectHandle<Self>) -> DirectHandle<Self> {
        if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase)
            || n > BigIntBase::kMaxBits as usize
        {
            return x;
        }
        if n == 0 {
            return DirectHandle::<Self>::internal_new_T_674_f08ef(MutableBigInt::Zero_Isolate(
                isolate,
                allocation_type::kYoung,
            ));
        }
        let needed_length = AsIntNResultLength(
            BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            n as u32,
        );
        if needed_length < 0 {
            return x;
        }
        let result =
            MutableBigInt::New_Isolate(isolate, needed_length as u32, allocation_type::kYoung).ToHandleChecked();
        let negative = AsIntN(
            MutableBigInt::rw_digits(result.internal_op_arrow_const_e867b().op_arrow()),
            BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
            n as u32,
        );
        MutableBigInt::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), negative);
        DirectHandle::<Self>::internal_new_T_674_f08ef(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result))
    }

    pub unsafe fn AsUintN(isolate: *mut Isolate, n: usize, x: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        if BigIntBase::is_zero(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(x);
        }
        if n == 0 {
            return MaybeDirectHandle::<Self>::new_T_263::<Self>(MutableBigInt::Zero_Isolate(
                isolate,
                allocation_type::kYoung,
            ));
        }
        let result: Handle<MutableBigInt>;
        if BigIntBase::sign(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase) {
            if n > BigIntBase::kMaxBits as usize {
                return MaybeDirectHandle::<Self>::internal_new_T_271_1b3f5(ThrowBigIntTooBig::<Self>(isolate));
            }
            let result_length = AsUintN_Neg_ResultLength(n as u32);
            result = MutableBigInt::New_Isolate(isolate, result_length, allocation_type::kYoung).ToHandleChecked();
            AsUintN_Neg(
                MutableBigInt::rw_digits(result.internal_op_arrow_const_e867b().op_arrow()),
                BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
                n as u32,
            );
        } else {
            if n >= BigIntBase::kMaxBits as usize {
                return MaybeDirectHandle::<Self>::new_T_259::<Self>(x);
            }
            let result_length = AsUintN_Pos_ResultLength(
                BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
                n as u32,
            );
            if result_length < 0 {
                return MaybeDirectHandle::<Self>::new_T_259::<Self>(x);
            }
            result =
                MutableBigInt::New_Isolate(isolate, result_length as u32, allocation_type::kYoung).ToHandleChecked();
            AsUintN_Pos(
                MutableBigInt::rw_digits(result.internal_op_arrow_const_e867b().op_arrow()),
                BigIntBase::digits(x.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const BigIntBase),
                n as u32,
            );
        }
        MaybeDirectHandle::<Self>::new_T_263::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result))
    }

    pub unsafe fn FromInt64_Isolate(isolate: *mut Isolate, n: isize, allocation: AllocationType) -> Handle<Self> {
        if n == 0 {
            return MutableBigInt::Zero_Isolate(isolate, allocation);
        }
        let length: u32 = 64 / BigIntBase::kDigitBits;
        let result = internal_Cast_T_SourceLocation_520_d4b93::<FreshlyAllocatedBigInt, MutableBigInt>(
            FactoryBase::<Factory>::internal_NewBigInt_u32_AllocationType_cc592(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                allocation,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let sign = n < 0;
        MutableBigInt::initialize_bitfield(result.internal_op_arrow_const_e867b().op_arrow(), sign, length);
        let absolute: usize = if !sign {
            n as usize
        } else if n == isize::MIN {
            isize::MAX as usize + 1
        } else {
            n.wrapping_neg() as usize
        };
        MutableBigInt::set_64_bits(result.internal_op_arrow_const_e867b().op_arrow(), absolute);
        MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result)
    }

    pub unsafe fn FromInt64_LocalIsolate(
        isolate: *mut LocalIsolate,
        n: isize,
        allocation: AllocationType,
    ) -> Handle<Self> {
        if n == 0 {
            return MutableBigInt::Zero_LocalIsolate(isolate, allocation);
        }
        let length: u32 = 64 / BigIntBase::kDigitBits;
        let result = internal_Cast_T_SourceLocation_520_d4b93::<FreshlyAllocatedBigInt, MutableBigInt>(
            FactoryBase::<LocalFactory>::internal_NewBigInt_u32_AllocationType_1bf9a(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                length,
                allocation,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let sign = n < 0;
        MutableBigInt::initialize_bitfield(result.internal_op_arrow_const_e867b().op_arrow(), sign, length);
        let absolute: usize = if !sign {
            n as usize
        } else if n == isize::MIN {
            isize::MAX as usize + 1
        } else {
            n.wrapping_neg() as usize
        };
        MutableBigInt::set_64_bits(result.internal_op_arrow_const_e867b().op_arrow(), absolute);
        MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result)
    }

    pub unsafe fn FromUint64_Isolate(isolate: *mut Isolate, n: usize, allocation: AllocationType) -> Handle<Self> {
        if n == 0 {
            return MutableBigInt::Zero_Isolate(isolate, allocation);
        }
        let length: u32 = 64 / BigIntBase::kDigitBits;
        let result = internal_Cast_T_SourceLocation_520_d4b93::<FreshlyAllocatedBigInt, MutableBigInt>(
            FactoryBase::<Factory>::internal_NewBigInt_u32_AllocationType_cc592(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length,
                allocation,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MutableBigInt::initialize_bitfield(result.internal_op_arrow_const_e867b().op_arrow(), false, length);
        MutableBigInt::set_64_bits(result.internal_op_arrow_const_e867b().op_arrow(), n);
        MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result)
    }

    pub unsafe fn FromUint64_LocalIsolate(
        isolate: *mut LocalIsolate,
        n: usize,
        allocation: AllocationType,
    ) -> Handle<Self> {
        if n == 0 {
            return MutableBigInt::Zero_LocalIsolate(isolate, allocation);
        }
        let length: u32 = 64 / BigIntBase::kDigitBits;
        let result = internal_Cast_T_SourceLocation_520_d4b93::<FreshlyAllocatedBigInt, MutableBigInt>(
            FactoryBase::<LocalFactory>::internal_NewBigInt_u32_AllocationType_1bf9a(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                length,
                allocation,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        MutableBigInt::initialize_bitfield(result.internal_op_arrow_const_e867b().op_arrow(), false, length);
        MutableBigInt::set_64_bits(result.internal_op_arrow_const_e867b().op_arrow(), n);
        MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result)
    }

    pub unsafe fn FromWords64(
        isolate: *mut Isolate,
        sign_bit: i32,
        words64_count: u32,
        words: *const usize,
    ) -> MaybeDirectHandle<Self> {
        if words64_count > BigIntBase::kMaxLength / (64 / BigIntBase::kDigitBits) {
            return MaybeDirectHandle::<Self>::internal_new_T_271_1b3f5(ThrowBigIntTooBig::<Self>(isolate));
        }
        if words64_count == 0 {
            return MaybeDirectHandle::<Self>::new_T_263::<Self>(MutableBigInt::Zero_Isolate(
                isolate,
                allocation_type::kYoung,
            ));
        }
        const { assert!(BigIntBase::kDigitBits == 64 || BigIntBase::kDigitBits == 32) };
        let mut length: u32 = (64 / BigIntBase::kDigitBits).wrapping_mul(words64_count);
        if BigIntBase::kDigitBits == 32 && (*words.offset(words64_count.wrapping_sub(1) as isize) as u64) < 1 << 32 {
            length = length.wrapping_sub(1);
        }
        let mut result = Handle::<MutableBigInt>::new();
        if !MutableBigInt::New_Isolate(isolate, length, allocation_type::kYoung)
            .internal_ToHandle_T_const_64_1503d(&raw mut result)
        {
            return MaybeDirectHandle::<Self>::new();
        }
        MutableBigInt::set_sign(result.internal_op_arrow_const_e867b().op_arrow(), sign_bit != 0);
        if BigIntBase::kDigitBits == 64 {
            for i in 0..length {
                MutableBigInt::set_digit(
                    result.internal_op_arrow_const_e867b().op_arrow(),
                    i,
                    *words.offset(i as isize),
                );
            }
        } else {
            let mut i: u32 = 0;
            while i < length {
                let lo = *words.offset((i / 2) as isize);
                let hi = *words.offset((i / 2) as isize) >> 32;
                MutableBigInt::set_digit(result.internal_op_arrow_const_e867b().op_arrow(), i, lo);
                if i.wrapping_add(1) < length {
                    MutableBigInt::set_digit(result.internal_op_arrow_const_e867b().op_arrow(), i.wrapping_add(1), hi);
                }
                i = i.wrapping_add(2);
            }
        }
        MaybeDirectHandle::<Self>::new_T_263::<Self>(MutableBigInt::MakeImmutable_Handle_MutableBigInt_301(result))
    }

    pub unsafe fn Words64Count(this: *mut Self) -> u32 {
        const { assert!(BigIntBase::kDigitBits == 64 || BigIntBase::kDigitBits == 32) };
        BigIntBase::length(this as *const BigIntBase).wrapping_add(if BigIntBase::kDigitBits == 32
            && BigIntBase::length(this as *const BigIntBase) % 2 == 1
        {
            1i32
        } else {
            0i32
        } as u32)
    }

    pub unsafe fn ToWordsArray64(this: *mut Self, sign_bit: *mut i32, words64_count: *mut u32, words: *mut usize) {
        *sign_bit = BigIntBase::sign(this as *const BigIntBase) as i32;
        let mut available_words = *words64_count;
        *words64_count = Self::Words64Count(this);
        if available_words == 0 {
            return;
        }
        let len = BigIntBase::length(this as *const BigIntBase);
        if BigIntBase::kDigitBits == 64 {
            let mut i: u32 = 0;
            while i < len && i < available_words {
                *words.offset(i as isize) = BigIntBase::digit(this as *const BigIntBase, i);
                i = i.wrapping_add(1);
            }
        } else {
            let mut i: u32 = 0;
            while i < len && available_words > 0 {
                let lo = BigIntBase::digit(this as *const BigIntBase, i);
                let hi: usize = if i.wrapping_add(1) < len {
                    BigIntBase::digit(this as *const BigIntBase, i.wrapping_add(1))
                } else {
                    0
                };
                *words.offset((i / 2) as isize) = lo | (hi << 32);
                available_words = available_words.wrapping_sub(1);
                i = i.wrapping_add(2);
            }
        }
    }
}

impl MutableBigInt {
    /// Returns the least significant 64 bits, simulating two's complement
    /// representation.
    pub unsafe fn GetRawBits(x: *mut BigIntBase, lossless: *mut bool) -> usize {
        if !lossless.is_null() {
            *lossless = true;
        }
        if BigIntBase::is_zero(x) {
            return 0;
        }
        let len = BigIntBase::length(x);
        const { assert!(BigIntBase::kDigitBits == 64 || BigIntBase::kDigitBits == 32) };
        if !lossless.is_null() && len > 64 / BigIntBase::kDigitBits {
            *lossless = false;
        }
        let mut raw = BigIntBase::digit(x, 0);
        if BigIntBase::kDigitBits == 32 && len > 1 {
            raw |= BigIntBase::digit(x, 1) << 32;
        }
        // Simulate two's complement. MSVC dislikes "-raw".
        if BigIntBase::sign(x) { (!raw).wrapping_add(1) } else { raw }
    }
}

impl BigInt {
    pub unsafe fn AsInt64(this: *mut Self, lossless: *mut bool) -> isize {
        let raw = MutableBigInt::GetRawBits(this as *mut BigIntBase, lossless);
        let result = raw as isize;
        if !lossless.is_null() && (result < 0) != BigIntBase::sign(this as *const BigIntBase) {
            *lossless = false;
        }
        result
    }

    pub unsafe fn AsUint64(this: *mut Self, lossless: *mut bool) -> usize {
        let result = MutableBigInt::GetRawBits(this as *mut BigIntBase, lossless);
        if !lossless.is_null() && BigIntBase::sign(this as *const BigIntBase) {
            *lossless = false;
        }
        result
    }
}

impl MutableBigInt {
    pub unsafe fn set_64_bits(this: *mut Self, bits: usize) {
        const { assert!(BigIntBase::kDigitBits == 64 || BigIntBase::kDigitBits == 32) };
        if BigIntBase::kDigitBits == 64 {
            Self::set_digit(this, 0, bits);
        } else {
            Self::set_digit(this, 0, bits & 0xFFFFFFFF);
            Self::set_digit(this, 1, bits >> 32);
        }
    }
}

impl BigIntBase {
    pub unsafe fn BigIntBaseShortPrint(this: *mut Self, os: *mut ostream) {
        if Self::sign(this) {
            op_shl_char_traits_i8_i8_ptr(os, c"-".as_ptr());
        }
        let len = Self::length(this);
        if len == 0 {
            op_shl_char_traits_i8_i8_ptr(os, c"0".as_ptr());
            return;
        }
        if len > 1 {
            op_shl_char_traits_i8_i8_ptr(os, c"...".as_ptr());
        }
        ostream::op_shl_usize(os, Self::digit(this, 0));
    }
}

pub unsafe fn MutableBigInt_AbsoluteAddAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let mut R = MutableBigInt::rw_digits(result.op_arrow());
    let top_digit = Add_Digits(
        R,
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    // Our result size prediction for addition is currently not very precise,
    // so the top digit is very often zero.
    // TODO(jkummerow): Consider predicting the result size more precisely.
    MutableBigInt::Canonicalize_u32(result, Digits::len(&raw mut R.base), top_digit);
}

pub unsafe fn MutableBigInt_AbsoluteSubAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let mut R = MutableBigInt::rw_digits(result.op_arrow());
    let top_digit = Subtract_Digits(
        R,
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    MutableBigInt::Canonicalize_u32(result, Digits::len(&raw mut R.base), top_digit);
}

/// Returns 0 if it succeeded to obtain the result of multiplication.
/// Returns 1 if the computation is interrupted.
pub unsafe fn MutableBigInt_AbsoluteMulAndCanonicalize(
    result_addr: usize,
    x_addr: usize,
    y_addr: usize,
    isolate_addr: usize,
) -> i32 {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let mut X = BigIntBase::digits(x.op_arrow() as *const BigIntBase);
    let mut Y = BigIntBase::digits(y.op_arrow() as *const BigIntBase);
    let mut Z = MutableBigInt::rw_digits(result.op_arrow());
    let mut parts = MultiplySmall(&raw mut Z, &raw mut X, &raw mut Y);
    let success = __Cr_get_T_610_8d36b::<bool, usize>(&raw mut parts);
    let top_digit = __Cr_get_T_610_04e97::<bool, usize>(&raw mut parts);
    if *success {
        MutableBigInt::Canonicalize_u32(result, Digits::len(&raw mut Z.base), *top_digit);
        return 0;
    }
    let isolate = isolate_addr as *mut Isolate;
    let status = Processor::MultiplyLarge(Isolate::bigint_processor(isolate), &raw mut Z, &raw mut X, &raw mut Y);
    if status == status::kInterrupted {
        return 1;
    }
    MutableBigInt::Canonicalize_u32(result, Digits::len(&raw mut Z.base), Digits::msd(&raw mut Z.base));
    0
}

pub unsafe fn MutableBigInt_AbsoluteDivAndCanonicalize(
    result_addr: usize,
    x_addr: usize,
    y_addr: usize,
    isolate_addr: usize,
) -> i32 {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let mut X = BigIntBase::digits(x.op_arrow() as *const BigIntBase);
    let mut Y = BigIntBase::digits(y.op_arrow() as *const BigIntBase);
    let mut Z = MutableBigInt::rw_digits(result.op_arrow());
    let mut parts = DivideSmall(&raw mut Z, X, &raw mut Y);
    let success = __Cr_get_T_610_8d36b::<bool, usize>(&raw mut parts);
    let top_digit = __Cr_get_T_610_04e97::<bool, usize>(&raw mut parts);
    if *success {
        MutableBigInt::Canonicalize_u32(result, Digits::len(&raw mut Z.base), *top_digit);
        return 0;
    }
    let isolate = isolate_addr as *mut Isolate;
    let status = Processor::DivideLarge(Isolate::bigint_processor(isolate), &raw mut Z, &raw mut X, &raw mut Y);
    if status == status::kInterrupted {
        return 1;
    }
    MutableBigInt::Canonicalize_u32(result, Digits::len(&raw mut Z.base), Digits::msd(&raw mut Z.base));
    0
}

pub unsafe fn MutableBigInt_AbsoluteModAndCanonicalize(
    result_addr: usize,
    x_addr: usize,
    y_addr: usize,
    isolate_addr: usize,
) -> i32 {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    // Check for the cached fast path first. This code is tuned to avoid
    // overhead, which includes ordering operations such that as little
    // spilling as possible is necessary.
    let isolate = isolate_addr as *mut Isolate;
    let heap = Isolate::heap(isolate);
    if y.base.base.op_eq::<1>(Heap::cached_bigint_divisor(heap).base) {
        let mut X = BigIntBase::digits(x.op_arrow() as *const BigIntBase);
        let processor = Isolate::bigint_processor(isolate);
        if Digits::len(&raw mut X) <= 2u32.wrapping_mul(Digits::len(Processor::GetCachedDivisor(processor))) {
            let mut Z = MutableBigInt::rw_digits(result.op_arrow());
            let top_digit = Processor::CachedMod(processor, &raw mut Z, &raw mut X);
            MutableBigInt::Canonicalize_u32(result, Digits::len(&raw mut Z.base), top_digit);
            return 0;
        }
        // Note for future improvements: it might be nice to support bigger
        // X.len(), e.g. by proceeding in two steps, or by caching a larger
        // inverse (and perhaps only using parts of it as needed).
    } else {
        let processor = Isolate::bigint_processor(isolate);
        let mut Y = BigIntBase::digits(y.op_arrow() as *const BigIntBase);
        if y.base.base.op_eq::<1>(Heap::next_cached_bigint_divisor(heap).base) {
            // If we didn't have a cache hit, see if it's time to cache the current
            // divisor now. Only cache divisors that we see a lot.
            if Processor::inc_divisor_count(processor) == MutableBigInt_AbsoluteModAndCanonicalize_kCachingThreshold {
                rt::check!(
                    Digits::len(&raw mut Y) >= 2 && Digits::len(&raw mut Y) <= Processor::kMaxCachedModDivisorSize,
                    V8_Fatal,
                    c"Y.len() >= 2 && Y.len() <= bigint::Processor::kMaxCachedModDivisorSize"
                );
                Heap::SetCachedBigIntDivisor(heap, y);
                if Processor::CachedMod_MakeInverse(processor, &raw mut Y) == status::kInterrupted {
                    return 1;
                }
            }
        } else if Digits::len(&raw mut Y) >= 2 && Digits::len(&raw mut Y) <= Processor::kMaxCachedModDivisorSize {
            Heap::SetNextCachedBigIntDivisor(heap, y);
            Processor::reset_divisor_count(processor);
        }
    }
    let mut X = BigIntBase::digits(x.op_arrow() as *const BigIntBase);
    let mut Y = BigIntBase::digits(y.op_arrow() as *const BigIntBase);
    let mut Z = MutableBigInt::rw_digits(result.op_arrow());
    let mut parts = ModuloSmall(&raw mut Z, &raw mut X, &raw mut Y);
    let success = __Cr_get_T_610_8d36b::<bool, usize>(&raw mut parts);
    let top_digit = __Cr_get_T_610_04e97::<bool, usize>(&raw mut parts);
    if *success {
        MutableBigInt::Canonicalize_u32(result, Digits::len(&raw mut Z.base), *top_digit);
        return 0;
    }
    let status = Processor::ModuloLarge(Isolate::bigint_processor(isolate), &raw mut Z, &raw mut X, &raw mut Y);
    if status == status::kInterrupted {
        return 1;
    }
    MutableBigInt::Canonicalize_u32(result, Digits::len(&raw mut Z.base), Digits::msd(&raw mut Z.base));
    0
}

/// If we didn't have a cache hit, see if it's time to cache the current
/// divisor now. Only cache divisors that we see a lot.
pub const MutableBigInt_AbsoluteModAndCanonicalize_kCachingThreshold: i32 = 100;

pub unsafe fn MutableBigInt_BitwiseAndPosPosAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    BitwiseAnd_PosPos(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    MutableBigInt::Canonicalize(result);
}

pub unsafe fn MutableBigInt_BitwiseAndNegNegAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    BitwiseAnd_NegNeg(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    MutableBigInt::Canonicalize(result);
}

pub unsafe fn MutableBigInt_BitwiseAndPosNegAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    BitwiseAnd_PosNeg(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    MutableBigInt::Canonicalize(result);
}

pub unsafe fn MutableBigInt_BitwiseOrPosPosAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    BitwiseOr_PosPos(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    MutableBigInt::Canonicalize(result);
}

pub unsafe fn MutableBigInt_BitwiseOrNegNegAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    BitwiseOr_NegNeg(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    MutableBigInt::Canonicalize(result);
}

pub unsafe fn MutableBigInt_BitwiseOrPosNegAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    BitwiseOr_PosNeg(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    MutableBigInt::Canonicalize(result);
}

pub unsafe fn MutableBigInt_BitwiseXorPosPosAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    BitwiseXor_PosPos(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    MutableBigInt::Canonicalize(result);
}

pub unsafe fn MutableBigInt_BitwiseXorNegNegAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    BitwiseXor_NegNeg(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    MutableBigInt::Canonicalize(result);
}

pub unsafe fn MutableBigInt_BitwiseXorPosNegAndCanonicalize(result_addr: usize, x_addr: usize, y_addr: usize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let y = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(y_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    BitwiseXor_PosNeg(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        BigIntBase::digits(y.op_arrow() as *const BigIntBase),
    );
    MutableBigInt::Canonicalize(result);
}

pub unsafe fn MutableBigInt_LeftShiftAndCanonicalize(result_addr: usize, x_addr: usize, shift: isize) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    LeftShift(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        shift as usize,
    );
    MutableBigInt::Canonicalize(result);
}

pub unsafe fn RightShiftResultLength(x_addr: usize, x_sign: u32, shift: isize) -> u32 {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let mut state = RightShiftState::new();
    let length = RightShift_ResultLength(
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        x_sign != 0,
        shift as usize,
        &raw mut state,
    );
    // Must match the same-named constant in builtins-bigint.tq!
    // TODO(jkummerow): Make this more robust.
    // {length} should be non-negative and fit in 30 bits.
    (state.must_round_down as u32).wrapping_shl(RightShiftResultLength_kMustRoundDownBitShift) | length
}

/// Must match the same-named constant in builtins-bigint.tq!
/// TODO(jkummerow): Make this more robust.
pub const RightShiftResultLength_kMustRoundDownBitShift: u32 = 30;

pub unsafe fn MutableBigInt_RightShiftAndCanonicalize(
    result_addr: usize,
    x_addr: usize,
    shift: isize,
    must_round_down: u32,
) {
    let x = internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
        Tagged_Object::new_usize(x_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let result = internal_Cast_Tagged_Object_SourceLocation_520_19179::<MutableBigInt>(
        Tagged_Object::new_usize(result_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let state = RightShiftState { must_round_down: must_round_down == 1 };
    RightShift(
        MutableBigInt::rw_digits(result.op_arrow()),
        BigIntBase::digits(x.op_arrow() as *const BigIntBase),
        shift as usize,
        &raw const state,
    );
    MutableBigInt::Canonicalize(result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBase {
    pub base: PrimitiveHeapObject,
    pub bitfield_: atomic_u32,
    pub flexible_array_member_data_: [UnalignedValueMember<usize>; 0],
}
// kMaxLength definition assumes this:
const _: () = assert!(BigIntBase::kDigitSize == kSystemPointerSize as u32);

impl BigIntBase {
    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 {
        BitField_u32_8_24::base_decode_u32_f0a0f::<{ base_kMask_65ab0 }, { base_kShift_20d63 }>(
            <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).bitfield_.base.base,
                memory_order_relaxed,
            ),
        )
    }

    /// For use by the GC.
    #[inline]
    pub unsafe fn length_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> u32 {
        BitField_u32_8_24::base_decode_u32_f0a0f::<{ base_kMask_65ab0 }, { base_kShift_20d63 }>(
            <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).bitfield_.base.base,
                memory_order_acquire,
            ),
        )
    }

    /// Maximum BigInt length, somewhat arbitrarily chosen.
    pub const kMaxBitsBits: u32 = 30;

    pub const kMaxLength: u32 = (((1 << Self::kMaxBitsBits) - 1) / (kSystemPointerSize * kBitsPerByte)) as u32;

    /// ~1 billion.
    pub const kMaxBits: u32 = Self::kMaxLength * kSystemPointerSize as u32 * kBitsPerByte as u32;

    pub const kDigitSize: u32 = size_of::<usize>() as u32;

    pub const kDigitBits: u32 = Self::kDigitSize * kBitsPerByte as u32;

    /// sign() == true means negative.
    #[inline]
    pub unsafe fn sign(this: *const Self) -> bool {
        BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>(
            <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).bitfield_.base.base,
                memory_order_relaxed,
            ),
        )
    }

    #[inline]
    pub unsafe fn digit(this: *const Self, n: u32) -> usize {
        <UnalignedValueMember<usize>>::internal_value_const_7f954(
            (Self::raw_digits_const(this) as *const UnalignedValueMember<usize>).offset(n as isize),
        )
    }

    #[inline]
    pub unsafe fn is_zero(this: *const Self) -> bool { Self::length(this) == 0 }

    #[inline]
    pub unsafe fn OffsetOfDataStart_BigInt() -> i32 { offset_of!(BigInt, base.flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn raw_digits_const(this: *const Self) -> *const [UnalignedValueMember<usize>; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn raw_digits(this: *mut Self) -> *mut [UnalignedValueMember<usize>; 0] {
        &raw mut (*this).flexible_array_member_data_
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
    pub unsafe fn ToBoolean(this: *mut Self) -> bool { !BigIntBase::is_zero(this as *const BigIntBase) }

    #[inline]
    pub unsafe fn Hash(this: *mut Self) -> u32 {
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
    pub unsafe fn IsNegative(this: *const Self) -> bool { BigIntBase::sign(this as *const BigIntBase) }

    #[inline]
    pub unsafe fn SizeFor(length: u32) -> u32 {
        (size_of::<Self>() as u32).wrapping_add(length.wrapping_mul(BigIntBase::kDigitSize))
    }
}
