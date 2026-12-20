// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/types.cc, src/compiler/turboshaft/types.h

use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::imports::nextafter;
use crate::lib::math;
use crate::lib::algorithm::unique;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec, hex};
use crate::lib::iterator::distance;
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, nullopt_t, optional};
use crate::lib::ostream::{basic_ostream, print_i8, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::container_utils::{sort, vector_append};
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, Vector, vector_of_2, vector_of_initializer_list};
use crate::src::codegen::external_reference::Eq;
use crate::src::common::globals::AllocationType;
use crate::src::compiler::turboshaft::type_parser::TypeParser;
use crate::src::copies::lib::utility::{eq_f32, eq_f64};
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftFloat64SetType, TurboshaftType, TurboshaftWord32RangeType,
    TurboshaftWord32SetType, TurboshaftWord64RangeType, TurboshaftWord64SetType,
};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use rt::offset_of;

#[inline]
pub unsafe fn is_minus_zero_f64(value: f64) -> bool { is_minus_zero(value) }

#[inline]
pub unsafe fn is_minus_zero_f32(value: f32) -> bool { is_minus_zero(value as f64) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeForBits32 {
    pub _empty: u8,
}

impl TypeForBits32 {
    pub const NAN: f32 = f32::NAN;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeForBits64 {
    pub _empty: u8,
}

impl TypeForBits64 {
    pub const NAN: f64 = f64::NAN;
}

/// gcc versions < 9 may produce the following compilation error:
/// > '<anonymous>' is used uninitialized in this function
/// if Payload_Empty is initialized without any data, link to a relevant bug:
/// https://gcc.gnu.org/bugzilla/show_bug.cgi?id=86465
/// A workaround is to add a dummy value which is zero initialized by default.
/// More information as well as a sample reproducible code can be found at the
/// comment section of this CL crrev.com/c/4057111
/// TODO(nicohartmann@): Remove dummy once all platforms are using gcc >= 9.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PayloadEmpty {
    pub dummy: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PayloadRange<T> {
    pub min: T,
    pub max: T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PayloadInlineSet<T> {
    pub elements: [T; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PayloadOutlineSet<T> {
    pub array: *mut T,
}

pub unsafe fn next_smaller_f64(v: f64) -> f64 { nextafter(v, -f64::INFINITY) }

pub unsafe fn next_smaller_f32(v: f32) -> f32 { math::nextafter(v, -f32::INFINITY) }

pub unsafe fn next_larger(v: f64) -> f64 { nextafter(v, f64::INFINITY) }

pub unsafe fn next_smaller_u32(v: u32) -> u32 { v.wrapping_sub(1) }

pub unsafe fn next_larger_u32(v: u32) -> u32 { v.wrapping_add(1) }

pub const NAN_V_32: f32 = TypeForBits32::NAN;

pub const NAN_V_64: f64 = TypeForBits64::NAN;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Type {
    /// {header} can be  used for faster hashing or comparison.
    pub header: usize,
    /// Access through get_payload<>().
    /// Type specific data
    pub payload: [usize; 2],
}

impl Type {
    #[inline(always)]
    pub unsafe fn kind_value(&self) -> *mut TypeKind { &raw const self.header as *mut TypeKind }

    #[inline(always)]
    pub unsafe fn sub_kind(&self) -> *mut u8 { (&raw const self.header as *mut u8).add(1) }

    #[inline(always)]
    pub unsafe fn set_size(&self) -> *mut u8 { (&raw const self.header as *mut u8).add(2) }

    #[inline(always)]
    pub unsafe fn reserved(&self) -> *mut u8 { (&raw const self.header as *mut u8).add(3) }

    #[inline(always)]
    pub unsafe fn bitfield(&self) -> *mut u32 { (&raw const self.header as *mut u8).add(4) as *mut u32 }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeKind {
    Invalid,
    None,
    Word32,
    Word64,
    Float32,
    Float64,
    Tuple,
    Any,
}

/// Some operations cannot express the result precisely in a type, e.g. when an
/// intersection with a wrapping range may produce to disconnect subranges,
/// which cannot be represented. {ResolutionMode} allows to specify what the
/// operation should do when the result cannot be represented precisely.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResolutionMode {
    /// Return Type::invalid().
    PreciseOrInvalid,
    /// Return a safe over approximation.
    OverApproximate,
    /// Return the greatest lower bound that can be represented.
    GreatestLowerBound,
}

impl TypeKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn kind(number: u8) -> Self {
        if !matches!(number, 0..=7) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Type {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { Self::construct_with_kind(this, TypeKind::Invalid); }

    /// Type constructors
    #[inline]
    pub unsafe fn invalid() -> Self {
        rt::local!(v = Self::construct());
        *v
    }

    #[inline]
    pub unsafe fn none() -> Self {
        rt::local!(v = Self::construct_with_kind(TypeKind::None));
        *v
    }

    #[inline]
    pub unsafe fn any() -> Self {
        rt::local!(v = Self::construct_with_kind(TypeKind::Any));
        *v
    }

    /// Checks and casts
    #[inline]
    pub unsafe fn kind(this: *const Self) -> TypeKind { *(*this).kind_value() }

    #[inline]
    pub unsafe fn is_invalid(this: *const Self) -> bool { matches!(*(*this).kind_value(), TypeKind::Invalid) }

    #[inline]
    pub unsafe fn is_none(this: *const Self) -> bool { matches!(*(*this).kind_value(), TypeKind::None) }

    #[inline]
    pub unsafe fn is_word32(this: *const Self) -> bool { matches!(*(*this).kind_value(), TypeKind::Word32) }

    #[inline]
    pub unsafe fn is_word64(this: *const Self) -> bool { matches!(*(*this).kind_value(), TypeKind::Word64) }

    #[inline]
    pub unsafe fn is_tuple(this: *const Self) -> bool { matches!(*(*this).kind_value(), TypeKind::Tuple) }

    #[inline]
    pub unsafe fn is_any(this: *const Self) -> bool { matches!(*(*this).kind_value(), TypeKind::Any) }

    #[inline]
    pub unsafe fn as_word_32(this: *const Self) -> *const WordType<32> { Self::as_word32(this) }

    #[inline]
    pub unsafe fn as_word_64(this: *const Self) -> *const WordType<64> { Self::as_word64(this) }

    #[inline]
    pub unsafe fn as_float_32(this: *const Self) -> *const FloatType<32> { Self::as_float32(this) }

    #[inline]
    pub unsafe fn as_float_64(this: *const Self) -> *const FloatType<64> { Self::as_float64(this) }

    #[inline]
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        rt::object!(stream = basic_stringstream::construct());
        Self::print_to(this, (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream);
        basic_stringstream::str(ret, stream);
    }

    #[inline]
    pub unsafe fn construct_with_kind_and_sub_kind_payload_empty(
        this: *mut Self,
        kind: TypeKind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const PayloadEmpty,
    ) {
        *(*this).kind_value() = kind;
        *(*this).sub_kind() = sub_kind;
        *(*this).set_size() = set_size;
        *(*this).reserved() = reserved;
        *(*this).bitfield() = bitfield;
        rt::memcpy_inline(
            &raw mut (*this).payload[0] as *mut rt::c_void,
            payload as *const rt::c_void,
            size_of::<PayloadEmpty>(),
        );
        rt::memset_inline(
            (&raw mut (*this).payload[0] as *mut u8).add(size_of::<PayloadEmpty>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<PayloadEmpty>(),
        );
    }

    #[inline]
    pub unsafe fn new<Payload: Copy>(
        kind: TypeKind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload,
    ) -> Self {
        let mut this = Self { header: 0, payload: rt::room!([usize; 2]) };
        *this.kind_value() = kind;
        *this.sub_kind() = sub_kind;
        *this.set_size() = set_size;
        *this.reserved() = reserved;
        *this.bitfield() = bitfield;
        rt::memcpy_inline(
            &raw mut this.payload[0] as *mut rt::c_void,
            payload as *const rt::c_void,
            size_of::<Payload>(),
        );
        this
    }

    #[inline]
    pub unsafe fn construct_with_kind_and_sub_kind<Payload: Copy>(
        this: *mut Self,
        kind: TypeKind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload,
    ) {
        *(*this).kind_value() = kind;
        *(*this).sub_kind() = sub_kind;
        *(*this).set_size() = set_size;
        *(*this).reserved() = reserved;
        *(*this).bitfield() = bitfield;
        (*this).payload[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload[0] as *mut u8).add(size_of::<Payload>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload>(),
        );
    }

    #[inline]
    pub unsafe fn get_payload<Payload: Copy>(this: *const Self) -> *const Payload {
        &raw const (*this).payload[0] as *const Payload
    }

    #[inline]
    pub unsafe fn construct_with_kind(this: *mut Self, kind: TypeKind) {
        Self::construct_with_kind_and_sub_kind_payload_empty(this, kind, 0, 0, 0, 0, &PayloadEmpty { dummy: 0 });
    }
}

const _: () = assert!(size_of::<Type>() == 24);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordType<const BITS: usize> {
    pub base: Type,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WordTypeSubKind {
    Range,
    Set,
}

pub const MAX_INLINE_SET_SIZE: i32 = 2;

impl WordTypeSubKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn sub_kind_32(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }

    #[inline(always)]
    pub const fn sub_kind_64(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub const MAX_SET_SIZE: i32 = 8;

impl WordType<32> {
    /// Constructors
    #[inline]
    pub unsafe fn any() -> Self { Self::range_with_from(0, u32::MAX, std::ptr::null_mut::<Zone>()) }

    #[inline]
    pub unsafe fn range_with_from(from: u32, to: u32, zone: *mut Zone) -> Self {
        // Normalize ranges smaller than {kMaxSetSize} to sets.
        if to >= from {
            // (to - from + 1) <= kMaxSetSize
            if to.wrapping_sub(from) <= (MAX_SET_SIZE - 1) as u32 {
                // Normalizing non-wrapping ranges to a Set.
                rt::object!(SmallVector<u32, 8>, elements = <SmallVector<u32, 8>>::construct_3());
                for i in from..to {
                    <SmallVector<u32, 8>>::push_back(elements, i);
                }
                <SmallVector<u32, 8>>::push_back(elements, to);
                return Self::set::<u32, 8>(elements, zone);
            }
        } else {
            // (max - from + 1) + (to + 1) <= kMaxSetSize
            if u32::MAX.wrapping_sub(from).wrapping_add(to) <= (MAX_SET_SIZE - 2) as u32 {
                // Normalizing wrapping ranges to a Set.
                rt::object!(SmallVector<u32, 8>, elements = <SmallVector<u32, 8>>::construct_3());
                for i in from..u32::MAX {
                    <SmallVector<u32, 8>>::push_back(elements, i);
                }
                <SmallVector<u32, 8>>::push_back(elements, u32::MAX);
                for i in 0..to {
                    <SmallVector<u32, 8>>::push_back(elements, i);
                }
                <SmallVector<u32, 8>>::push_back(elements, to);
                sort::<SmallVector<u32, 8>, *mut u32>(elements);
                return Self::set::<u32, 8>(elements, zone);
            }
        }
        {
            let mut t = rt::room!(PayloadRange<u32>);
            {
                rt::local!(v, Self);
                t = PayloadRange::<u32> { min: from, max: to };
                Self::construct::<PayloadRange<u32>, { Self::KIND as u8 }>(v, WordTypeSubKind::Range, 0, &raw const t);
                *v
            }
        }
    }

    #[inline]
    pub unsafe fn set_initializer_list(elements: initializer_list<u32>, zone: *mut Zone) -> Self {
        Self::set_vector_vector(vector_of_initializer_list::<u32>(elements), zone)
    }

    #[inline]
    pub unsafe fn set_vector_vector(elements: ConstVector<u32>, zone: *mut Zone) -> Self {
        if elements.size() <= MAX_INLINE_SET_SIZE as usize {
            // Use inline storage.
            let mut p = rt::room!(PayloadInlineSet<u32>);
            p.elements[0] = *elements.index(0);
            if elements.size() > 1 {
                p.elements[1] = *elements.index(1);
            }
            {
                rt::local!(
                    Self,
                    v = Self::construct::<PayloadInlineSet<u32>, { Self::KIND as u8 }>(
                        WordTypeSubKind::Set,
                        elements.size() as u8,
                        &raw const p
                    )
                );
                *v
            }
        } else {
            let mut p = rt::room!(PayloadOutlineSet<u32>);
            p.array = Zone::allocate_array::<u32>(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.index(i);
            }
            {
                rt::local!(
                    Self,
                    v = Self::construct::<PayloadOutlineSet<u32>, { Self::KIND as u8 }>(
                        WordTypeSubKind::Set,
                        elements.size() as u8,
                        &raw const p
                    )
                );
                *v
            }
        }
    }

    #[inline]
    pub unsafe fn constant(constant: u32) -> Self {
        Self::set_initializer_list(
            initializer_list::<u32> { __begin: &[constant] as *const [u32; 1] as *const u32, __size: 1 },
            std::ptr::null_mut::<Zone>(),
        )
    }

    #[inline]
    pub unsafe fn is_any(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_to(this).wrapping_add(1) == Self::range_from(this)
    }

    #[inline]
    pub unsafe fn is_wrapping(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_from(this) > Self::range_to(this)
    }

    /// Accessors
    #[inline]
    pub unsafe fn range_from(this: *const Self) -> u32 {
        (*Type::get_payload::<PayloadRange<u32>>(this as *const Type)).min
    }

    #[inline]
    pub unsafe fn range_to(this: *const Self) -> u32 {
        (*Type::get_payload::<PayloadRange<u32>>(this as *const Type)).max
    }

    #[inline]
    pub unsafe fn set_element(this: *const Self, index: i32) -> u32 {
        *Self::set_elements::<u32>(this).index(index as usize)
    }

    #[inline]
    pub unsafe fn is_constant_with_value(this: *const Self, value: u32) -> bool {
        let mut c = Self::try_get_constant::<u32>(this);
        if c.to_bool() {
            return *optional::<u32>::deref_mut(&raw mut c) == value;
        }
        false
    }

    #[inline]
    pub unsafe fn unsigned_min(this: *const Self) -> u32 {
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                if Self::is_wrapping(this) {
                    0
                } else {
                    Self::range_from(this)
                }
            }
            WordTypeSubKind::Set => Self::set_element(this, 0),
        }
    }

    #[inline]
    pub unsafe fn unsigned_max(this: *const Self) -> u32 {
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                if Self::is_wrapping(this) {
                    u32::MAX
                } else {
                    Self::range_to(this)
                }
            }
            WordTypeSubKind::Set => Self::set_element(this, Self::set_size(this).wrapping_sub(1)),
        }
    }

    pub const KIND: TypeKind = TypeKind::Word32;

    #[inline]
    pub unsafe fn sub_kind(this: *const Self) -> WordTypeSubKind {
        WordTypeSubKind::sub_kind_32(*(*this).base.sub_kind())
    }

    /// Misc
    pub unsafe fn contains(this: *const Self, value: u32) -> bool {
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                if Self::is_wrapping(this) {
                    return Self::range_to(this) >= value || Self::range_from(this) <= value;
                }
                Self::range_from(this) <= value && value <= Self::range_to(this)
            }
            WordTypeSubKind::Set => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) == value {
                        return true;
                    }
                }
                false
            }
        }
    }

    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                (Self::range_from(this) == Self::range_from(other) && Self::range_to(this) == Self::range_to(other))
                    || (Self::is_any(this) && Self::is_any(other))
            }
            WordTypeSubKind::Set => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) != Self::set_element(other, i) {
                        return false;
                    }
                }
                true
            }
        }
    }

    pub unsafe fn is_subtype_of(this: *const Self, other: *const Self) -> bool {
        if Self::is_any(other) {
            return true;
        }
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                if Self::is_set(other) {
                    return false;
                }
                if Self::is_wrapping(this) == Self::is_wrapping(other) {
                    return Self::range_from(this) >= Self::range_from(other)
                        && Self::range_to(this) <= Self::range_to(other);
                }
                !Self::is_wrapping(this)
                    && (Self::range_to(this) <= Self::range_to(other)
                        || Self::range_from(this) >= Self::range_from(other))
            }
            WordTypeSubKind::Set => {
                if Self::is_set(other) && Self::set_size(this) > Self::set_size(other) {
                    return false;
                }
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if !Self::contains(other, Self::set_element(this, i)) {
                        return false;
                    }
                    i += 1;
                }
                true
            }
        }
    }

    pub unsafe fn least_upper_bound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        if Self::is_set(lhs) {
            if !Self::is_set(rhs) {
                if Self::set_size(lhs) == 1 {
                    let e = Self::set_element(lhs, 0);
                    if Self::is_wrapping(rhs) {
                        // If {rhs} already contains e, {rhs} is the upper bound.
                        if e <= Self::range_to(rhs) || Self::range_from(rhs) <= e {
                            return *rhs;
                        }
                        return if e.wrapping_sub(Self::range_to(rhs)) < Self::range_from(rhs).wrapping_sub(e) {
                            Self::range_with_from(Self::range_from(rhs), e, zone)
                        } else {
                            Self::range_with_from(e, Self::range_to(rhs), zone)
                        };
                    }
                    return Self::range_with_from(e.min(Self::range_from(rhs)), e.max(Self::range_to(rhs)), zone);
                }
                // TODO(nicohartmann@): A wrapping range may be a better fit in some
                // cases.
                return least_upper_bound_from_ranges_32(
                    Self::unsigned_min(lhs),
                    Self::unsigned_max(lhs),
                    Self::range_from(rhs),
                    Self::range_to(rhs),
                    zone,
                );
            }
            // Both sides are sets. We try to construct the combined set.
            rt::object!(SmallVector<u32, 16>, result_elements = <SmallVector<u32, 16>>::construct());
            vector_append::<u32>(result_elements, Self::set_elements::<u32>(lhs));
            vector_append::<u32>(result_elements, Self::set_elements::<u32>(rhs));
            sort::<SmallVector<u32, 16>, *mut u32>(result_elements);
            let it = unique::<*mut u32>(
                <SmallVector<u32, 16>>::begin(result_elements),
                <SmallVector<u32, 16>>::end(result_elements),
            );
            <SmallVector<u32, 16>>::pop_back(
                result_elements,
                distance::<*mut u32>(it, <SmallVector<u32, 16>>::end(result_elements)) as usize,
            );
            if <SmallVector<u32, 16>>::size(result_elements) <= MAX_SET_SIZE as usize {
                return Self::set::<u32, 16>(result_elements, zone);
            }
            // We have to construct a range instead.
            // TODO(nicohartmann@): A wrapping range may be a better fit in some cases.
            return Self::range_with_from(
                *<SmallVector<u32, 16>>::front(result_elements),
                *<SmallVector<u32, 16>>::back(result_elements),
                zone,
            );
        } else if Self::is_set(rhs) {
            return Self::least_upper_bound(rhs, lhs, zone);
        }
        // Both sides are ranges.
        least_upper_bound_from_ranges_32(
            Self::range_from(lhs),
            Self::range_to(lhs),
            Self::range_from(rhs),
            Self::range_to(rhs),
            zone,
        )
    }

    pub unsafe fn intersect(
        lhs: *const Self,
        rhs: *const Self,
        resolution_mode: ResolutionMode,
        zone: *mut Zone,
    ) -> Type {
        if Self::is_any(lhs) {
            return (*rhs).base;
        }
        if Self::is_any(rhs) {
            return (*lhs).base;
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::object!(SmallVector<u32, 16>, result_elements = <SmallVector<u32, 16>>::construct());
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element(x, i);
                if Self::contains(y, element) {
                    <SmallVector<u32, 16>>::push_back(result_elements, element);
                }
                i += 1;
            }
            if <SmallVector<u32, 16>>::empty(result_elements) {
                return Type::none();
            }
            return Self::set::<u32, 16>(result_elements, zone).base;
        }
        let lhs_wrapping = Self::is_wrapping(lhs);
        if !lhs_wrapping && !Self::is_wrapping(rhs) {
            let result_from = Self::range_from(lhs).max(Self::range_from(rhs));
            let result_to = Self::range_to(lhs).min(Self::range_to(rhs));
            return if result_to < result_from {
                Type::none()
            } else {
                Self::range_with_from(result_from, result_to, zone).base
            };
        }
        if lhs_wrapping && Self::is_wrapping(rhs) {
            // Intersection of wrapping ranges:
            // Case 1:
            // lhs: |-------|         |-------------|
            //           lhs_to    lhs_from
            //
            // rhs: |------------|         |--------|
            //                rhs_to    rhs_from
            //
            // res: |-------|              |--------|
            if Self::range_to(lhs) < Self::range_from(rhs) && Self::range_to(rhs) < Self::range_from(lhs) {
                let result_from = Self::range_from(lhs).max(Self::range_from(rhs));
                let result_to = Self::range_to(lhs).min(Self::range_to(rhs));
                let result = Self::range_with_from(result_from, result_to, zone);
                // The result might be optimized to be a Set instead of Range, if it has
                // only a few elements. But if it's Range, then it's a wrapping range.
                return result.base;
            }
            // Case 2:
            // lhs: |-------------|         |-------|
            //                 lhs_to    lhs_from
            //
            // rhs: |----|      |-------------------|
            //        rhs_to rhs_from
            //
            // res: |----|      |-|         |-------|
            // (not reprensentable as a wrapped range)
            //
            // Case 3:
            // lhs: |----|         |----------------|
            //        lhs_to    lhs_from
            //
            // rhs: |------------------|      |-----|
            //                      rhs_to rhs_from
            //
            // res: |----|         |---|      |-----|
            // (not reprensentable as a wrapped range)

            match resolution_mode {
                ResolutionMode::PreciseOrInvalid => return Type::invalid(),
                ResolutionMode::OverApproximate => {
                    // Both lhs and rhs are valid overapproximations. Pick the smaller one.
                    let lhs_size: u32 = u32::MAX
                        .wrapping_sub(Self::range_from(lhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to(lhs).wrapping_add(1));
                    let rhs_size: u32 = u32::MAX
                        .wrapping_sub(Self::range_from(rhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to(rhs).wrapping_add(1));
                    if lhs_size < rhs_size {
                        return (*lhs).base;
                    }
                    if rhs_size < lhs_size {
                        return (*rhs).base;
                    }
                    return (*if Self::range_from(lhs) <= Self::range_from(rhs) { lhs } else { rhs }).base;
                }
                ResolutionMode::GreatestLowerBound => {
                    // The wrapping part [0, min(to1, to2)] U [max(from1, from2), max] is a
                    // valid maximal representable lower bound (under-approximation).
                    return Self::range_with_from(
                        Self::range_from(lhs).max(Self::range_from(rhs)),
                        Self::range_to(lhs).min(Self::range_to(rhs)),
                        zone,
                    )
                    .base;
                }
            }
        }
        let x: *const Self = if lhs_wrapping { lhs } else { rhs };
        let y: *const Self = if lhs_wrapping { rhs } else { lhs };
        let subrange_low = Self::intersect(
            y,
            &Self::range_with_from(0, Self::range_to(x), zone),
            ResolutionMode::PreciseOrInvalid,
            zone,
        );
        let subrange_high = Self::intersect(
            y,
            &Self::range_with_from(Self::range_from(x), u32::MAX, zone),
            ResolutionMode::PreciseOrInvalid,
            zone,
        );
        if Type::is_none(&raw const subrange_low) {
            return subrange_high;
        }
        if Type::is_none(&raw const subrange_high) {
            return subrange_low;
        }
        let mut s_l = *Type::as_word_32(&raw const subrange_low);
        let mut s_h = *Type::as_word_32(&raw const subrange_high);
        match resolution_mode {
            ResolutionMode::PreciseOrInvalid => Type::invalid(),
            ResolutionMode::OverApproximate => Self::least_upper_bound(&raw const s_l, &raw const s_h, zone).base,
            ResolutionMode::GreatestLowerBound => {
                (*if Self::unsigned_max(&raw const s_l).wrapping_sub(Self::unsigned_min(&raw const s_l))
                    < Self::unsigned_max(&raw const s_h).wrapping_sub(Self::unsigned_min(&raw const s_h))
                {
                    &raw mut s_h
                } else {
                    &raw mut s_l
                })
                .base
            }
        }
    }

    pub unsafe fn print_to(this: *const Self, stream: *mut basic_ostream) {
        print_str(stream, c"Word32".as_ptr());
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                print_str(
                    basic_ostream::shl_2(
                        basic_ostream::shl_u32(
                            print_str(
                                basic_ostream::shl_u32(
                                    basic_ostream::shl_2(print_str(stream, c"[0x".as_ptr()), Some(hex)),
                                    Self::range_from(this),
                                ),
                                c", 0x".as_ptr(),
                            ),
                            Self::range_to(this),
                        ),
                        Some(dec),
                    ),
                    c"]".as_ptr(),
                );
            }
            WordTypeSubKind::Set => {
                basic_ostream::shl_2(print_str(stream, c"{".as_ptr()), Some(hex));
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    print_str(stream, if i == 0 { c"0x".as_ptr() } else { c", 0x".as_ptr() });
                    basic_ostream::shl_u32(stream, Self::set_element(this, i));
                    i += 1;
                }
                print_str(basic_ostream::shl_2(stream, Some(dec)), c"}".as_ptr());
            }
        }
    }

    pub unsafe fn allocate_on_heap(this: *const Self, factory: *mut Factory) -> Handle<TurboshaftType> {
        if Self::is_range(this) {
            Handle::<TurboshaftType>::from_handle::<TurboshaftWord32RangeType>(
                Factory::new_turboshaft_word32_range_type(
                    factory,
                    Self::range_from(this),
                    Self::range_to(this),
                    AllocationType::Young,
                ),
            )
        } else {
            let result =
                Factory::new_turboshaft_word32_set_type(factory, Self::set_size(this) as u32, AllocationType::Young);
            let mut i: i32 = 0;
            while i < Self::set_size(this) {
                TurboshaftWord32SetType::set_elements(result.arrow().arrow(), i, Self::set_element(this, i));
                i += 1;
            }
            Handle::<TurboshaftType>::from_handle::<TurboshaftWord32SetType>(result)
        }
    }
}

impl WordType<64> {
    #[inline]
    pub unsafe fn any() -> Self { Self::range_with_from(0, usize::MAX, std::ptr::null_mut::<Zone>()) }

    #[inline]
    pub unsafe fn range_with_from(from: usize, to: usize, zone: *mut Zone) -> Self {
        // Normalize ranges smaller than {kMaxSetSize} to sets.
        if to >= from {
            // (to - from + 1) <= kMaxSetSize
            if to.wrapping_sub(from) <= (MAX_SET_SIZE - 1) as usize {
                // Normalizing non-wrapping ranges to a Set.
                rt::object!(SmallVector<usize, 8>, elements = <SmallVector<usize, 8>>::construct_3());
                for i in from..to {
                    <SmallVector<usize, 8>>::push_back(elements, i);
                }
                <SmallVector<usize, 8>>::push_back(elements, to);
                return Self::set::<usize, 8>(elements, zone);
            }
        } else {
            // (max - from + 1) + (to + 1) <= kMaxSetSize
            if usize::MAX.wrapping_sub(from).wrapping_add(to) <= (MAX_SET_SIZE - 2) as usize {
                // Normalizing wrapping ranges to a Set.
                rt::object!(SmallVector<usize, 8>, elements = <SmallVector<usize, 8>>::construct_3());
                for i in from..usize::MAX {
                    <SmallVector<usize, 8>>::push_back(elements, i);
                }
                <SmallVector<usize, 8>>::push_back(elements, usize::MAX);
                for i in 0..to {
                    <SmallVector<usize, 8>>::push_back(elements, i);
                }
                <SmallVector<usize, 8>>::push_back(elements, to);
                sort::<SmallVector<usize, 8>, *mut usize>(elements);
                return Self::set::<usize, 8>(elements, zone);
            }
        }
        Self::new::<PayloadRange<usize>>(WordTypeSubKind::Range, 0, &PayloadRange::<usize> { min: from, max: to })
    }

    #[inline]
    pub unsafe fn set_initializer_list(elements: initializer_list<usize>, zone: *mut Zone) -> Self {
        Self::set_vector_vector(vector_of_initializer_list::<usize>(elements), zone)
    }

    #[inline]
    pub unsafe fn set_vector_vector(elements: ConstVector<usize>, zone: *mut Zone) -> Self {
        if elements.size() <= MAX_INLINE_SET_SIZE as usize {
            // Use inline storage.
            let mut p = rt::room!(PayloadInlineSet<usize>);
            p.elements[0] = *elements.index(0);
            if elements.size() > 1 {
                p.elements[1] = *elements.index(1);
            }
            Self::new::<PayloadInlineSet<usize>>(WordTypeSubKind::Set, elements.size() as u8, &raw const p)
        } else {
            let mut p = rt::room!(PayloadOutlineSet<usize>);
            p.array = Zone::allocate_array::<usize>(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.index(i);
            }
            {
                rt::local!(
                    Self,
                    v = Self::construct::<PayloadOutlineSet<usize>, { Self::KIND as u8 }>(
                        WordTypeSubKind::Set,
                        elements.size() as u8,
                        &raw const p
                    )
                );
                *v
            }
        }
    }

    #[inline]
    pub unsafe fn constant(constant: usize) -> Self {
        Self::set_initializer_list(
            initializer_list::<usize> { __begin: &[constant] as *const [usize; 1] as *const usize, __size: 1 },
            std::ptr::null_mut::<Zone>(),
        )
    }

    #[inline]
    pub unsafe fn is_any(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_to(this).wrapping_add(1) == Self::range_from(this)
    }

    #[inline]
    pub unsafe fn is_wrapping(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_from(this) > Self::range_to(this)
    }

    #[inline]
    pub unsafe fn range_from(this: *const Self) -> usize {
        (*Type::get_payload::<PayloadRange<usize>>(this as *const Type)).min
    }

    #[inline]
    pub unsafe fn range_to(this: *const Self) -> usize {
        (*Type::get_payload::<PayloadRange<usize>>(this as *const Type)).max
    }

    #[inline]
    pub unsafe fn set_element(this: *const Self, index: i32) -> usize {
        *Self::set_elements::<usize>(this).index(index as usize)
    }

    #[inline]
    pub unsafe fn is_constant_with_value(this: *const Self, value: usize) -> bool {
        let mut c = Self::try_get_constant::<usize>(this);
        if c.to_bool() {
            return *optional::<usize>::deref_mut(&raw mut c) == value;
        }
        false
    }

    #[inline]
    pub unsafe fn unsigned_min(this: *const Self) -> usize {
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                if Self::is_wrapping(this) {
                    0
                } else {
                    Self::range_from(this)
                }
            }
            WordTypeSubKind::Set => Self::set_element(this, 0),
        }
    }

    #[inline]
    pub unsafe fn unsigned_max(this: *const Self) -> usize {
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                if Self::is_wrapping(this) {
                    usize::MAX
                } else {
                    Self::range_to(this)
                }
            }
            WordTypeSubKind::Set => Self::set_element(this, Self::set_size(this).wrapping_sub(1)),
        }
    }

    pub const KIND: TypeKind = TypeKind::Word64;

    #[inline]
    pub unsafe fn sub_kind(this: *const Self) -> WordTypeSubKind {
        WordTypeSubKind::sub_kind_64(*(*this).base.sub_kind())
    }

    pub unsafe fn contains(this: *const Self, value: usize) -> bool {
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                if Self::is_wrapping(this) {
                    return Self::range_to(this) >= value || Self::range_from(this) <= value;
                }
                Self::range_from(this) <= value && value <= Self::range_to(this)
            }
            WordTypeSubKind::Set => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) == value {
                        return true;
                    }
                }
                false
            }
        }
    }

    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                (Self::range_from(this) == Self::range_from(other) && Self::range_to(this) == Self::range_to(other))
                    || (Self::is_any(this) && Self::is_any(other))
            }
            WordTypeSubKind::Set => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) != Self::set_element(other, i) {
                        return false;
                    }
                }
                true
            }
        }
    }

    pub unsafe fn is_subtype_of(this: *const Self, other: *const Self) -> bool {
        if Self::is_any(other) {
            return true;
        }
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                if Self::is_set(other) {
                    return false;
                }
                if Self::is_wrapping(this) == Self::is_wrapping(other) {
                    return Self::range_from(this) >= Self::range_from(other)
                        && Self::range_to(this) <= Self::range_to(other);
                }
                !Self::is_wrapping(this)
                    && (Self::range_to(this) <= Self::range_to(other)
                        || Self::range_from(this) >= Self::range_from(other))
            }
            WordTypeSubKind::Set => {
                if Self::is_set(other) && Self::set_size(this) > Self::set_size(other) {
                    return false;
                }
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if !Self::contains(other, Self::set_element(this, i)) {
                        return false;
                    }
                    i += 1;
                }
                true
            }
        }
    }

    pub unsafe fn least_upper_bound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        if Self::is_set(lhs) {
            if !Self::is_set(rhs) {
                if Self::set_size(lhs) == 1 {
                    let e = Self::set_element(lhs, 0);
                    if Self::is_wrapping(rhs) {
                        // If {rhs} already contains e, {rhs} is the upper bound.
                        if e <= Self::range_to(rhs) || Self::range_from(rhs) <= e {
                            return *rhs;
                        }
                        return if e.wrapping_sub(Self::range_to(rhs)) < Self::range_from(rhs).wrapping_sub(e) {
                            Self::range_with_from(Self::range_from(rhs), e, zone)
                        } else {
                            Self::range_with_from(e, Self::range_to(rhs), zone)
                        };
                    }
                    return Self::range_with_from(e.min(Self::range_from(rhs)), e.max(Self::range_to(rhs)), zone);
                }
                // TODO(nicohartmann@): A wrapping range may be a better fit in some
                // cases.
                return least_upper_bound_from_ranges_64(
                    Self::unsigned_min(lhs),
                    Self::unsigned_max(lhs),
                    Self::range_from(rhs),
                    Self::range_to(rhs),
                    zone,
                );
            }
            // Both sides are sets. We try to construct the combined set.
            rt::object!(SmallVector<usize, 16>, result_elements = <SmallVector<usize, 16>>::construct());
            vector_append::<usize>(result_elements, Self::set_elements::<usize>(lhs));
            vector_append::<usize>(result_elements, Self::set_elements::<usize>(rhs));
            sort::<SmallVector<usize, 16>, *mut usize>(result_elements);
            let it = unique::<*mut usize>(
                <SmallVector<usize, 16>>::begin(result_elements),
                <SmallVector<usize, 16>>::end(result_elements),
            );
            <SmallVector<usize, 16>>::pop_back(
                result_elements,
                distance::<*mut usize>(it, <SmallVector<usize, 16>>::end(result_elements)) as usize,
            );
            if <SmallVector<usize, 16>>::size(result_elements) <= MAX_SET_SIZE as usize {
                return Self::set::<usize, 16>(result_elements, zone);
            }
            // We have to construct a range instead.
            // TODO(nicohartmann@): A wrapping range may be a better fit in some cases.
            return Self::range_with_from(
                *<SmallVector<usize, 16>>::front(result_elements),
                *<SmallVector<usize, 16>>::back(result_elements),
                zone,
            );
        } else if Self::is_set(rhs) {
            return Self::least_upper_bound(rhs, lhs, zone);
        }
        // Both sides are ranges.
        least_upper_bound_from_ranges_64(
            Self::range_from(lhs),
            Self::range_to(lhs),
            Self::range_from(rhs),
            Self::range_to(rhs),
            zone,
        )
    }

    pub unsafe fn intersect(
        lhs: *const Self,
        rhs: *const Self,
        resolution_mode: ResolutionMode,
        zone: *mut Zone,
    ) -> Type {
        if Self::is_any(lhs) {
            return (*rhs).base;
        }
        if Self::is_any(rhs) {
            return (*lhs).base;
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::object!(SmallVector<usize, 16>, result_elements = <SmallVector<usize, 16>>::construct());
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element(x, i);
                if Self::contains(y, element) {
                    <SmallVector<usize, 16>>::push_back(result_elements, element);
                }
                i += 1;
            }
            if <SmallVector<usize, 16>>::empty(result_elements) {
                return Type::none();
            }
            return Self::set::<usize, 16>(result_elements, zone).base;
        }
        let lhs_wrapping = Self::is_wrapping(lhs);
        if !lhs_wrapping && !Self::is_wrapping(rhs) {
            let result_from = Self::range_from(lhs).max(Self::range_from(rhs));
            let result_to = Self::range_to(lhs).min(Self::range_to(rhs));
            return if result_to < result_from {
                Type::none()
            } else {
                Self::range_with_from(result_from, result_to, zone).base
            };
        }
        if lhs_wrapping && Self::is_wrapping(rhs) {
            // Intersection of wrapping ranges:
            // Case 1:
            // lhs: |-------|         |-------------|
            //           lhs_to    lhs_from
            //
            // rhs: |------------|         |--------|
            //                rhs_to    rhs_from
            //
            // res: |-------|              |--------|
            if Self::range_to(lhs) < Self::range_from(rhs) && Self::range_to(rhs) < Self::range_from(lhs) {
                let result_from = Self::range_from(lhs).max(Self::range_from(rhs));
                let result_to = Self::range_to(lhs).min(Self::range_to(rhs));
                let result = Self::range_with_from(result_from, result_to, zone);
                // The result might be optimized to be a Set instead of Range, if it has
                // only a few elements. But if it's Range, then it's a wrapping range.
                return result.base;
            }
            // Case 2:
            // lhs: |-------------|         |-------|
            //                 lhs_to    lhs_from
            //
            // rhs: |----|      |-------------------|
            //        rhs_to rhs_from
            //
            // res: |----|      |-|         |-------|
            // (not reprensentable as a wrapped range)
            //
            // Case 3:
            // lhs: |----|         |----------------|
            //        lhs_to    lhs_from
            //
            // rhs: |------------------|      |-----|
            //                      rhs_to rhs_from
            //
            // res: |----|         |---|      |-----|
            // (not reprensentable as a wrapped range)

            match resolution_mode {
                ResolutionMode::PreciseOrInvalid => return Type::invalid(),
                ResolutionMode::OverApproximate => {
                    // Both lhs and rhs are valid overapproximations. Pick the smaller one.
                    let lhs_size: usize = usize::MAX
                        .wrapping_sub(Self::range_from(lhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to(lhs).wrapping_add(1));
                    let rhs_size: usize = usize::MAX
                        .wrapping_sub(Self::range_from(rhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to(rhs).wrapping_add(1));
                    if lhs_size < rhs_size {
                        return (*lhs).base;
                    }
                    if rhs_size < lhs_size {
                        return (*rhs).base;
                    }
                    return (*if Self::range_from(lhs) <= Self::range_from(rhs) { lhs } else { rhs }).base;
                }
                ResolutionMode::GreatestLowerBound => {
                    // The wrapping part [0, min(to1, to2)] U [max(from1, from2), max] is a
                    // valid maximal representable lower bound (under-approximation).
                    return Self::range_with_from(
                        Self::range_from(lhs).max(Self::range_from(rhs)),
                        Self::range_to(lhs).min(Self::range_to(rhs)),
                        zone,
                    )
                    .base;
                }
            }
        }
        let x: *const Self = if lhs_wrapping { lhs } else { rhs };
        let y: *const Self = if lhs_wrapping { rhs } else { lhs };
        let subrange_low = Self::intersect(
            y,
            &Self::range_with_from(0, Self::range_to(x), zone),
            ResolutionMode::PreciseOrInvalid,
            zone,
        );
        let subrange_high = Self::intersect(
            y,
            &Self::range_with_from(Self::range_from(x), usize::MAX, zone),
            ResolutionMode::PreciseOrInvalid,
            zone,
        );
        if Type::is_none(&raw const subrange_low) {
            return subrange_high;
        }
        if Type::is_none(&raw const subrange_high) {
            return subrange_low;
        }
        let mut s_l = *Type::as_word_64(&raw const subrange_low);
        let mut s_h = *Type::as_word_64(&raw const subrange_high);
        match resolution_mode {
            ResolutionMode::PreciseOrInvalid => Type::invalid(),
            ResolutionMode::OverApproximate => Self::least_upper_bound(&raw const s_l, &raw const s_h, zone).base,
            ResolutionMode::GreatestLowerBound => {
                (*if Self::unsigned_max(&raw const s_l).wrapping_sub(Self::unsigned_min(&raw const s_l))
                    < Self::unsigned_max(&raw const s_h).wrapping_sub(Self::unsigned_min(&raw const s_h))
                {
                    &raw mut s_h
                } else {
                    &raw mut s_l
                })
                .base
            }
        }
    }

    pub unsafe fn print_to(this: *const Self, stream: *mut basic_ostream) {
        print_str(stream, c"Word64".as_ptr());
        match Self::sub_kind(this) {
            WordTypeSubKind::Range => {
                print_str(
                    basic_ostream::shl_2(
                        basic_ostream::shl_usize(
                            print_str(
                                basic_ostream::shl_usize(
                                    basic_ostream::shl_2(print_str(stream, c"[0x".as_ptr()), Some(hex)),
                                    Self::range_from(this),
                                ),
                                c", 0x".as_ptr(),
                            ),
                            Self::range_to(this),
                        ),
                        Some(dec),
                    ),
                    c"]".as_ptr(),
                );
            }
            WordTypeSubKind::Set => {
                basic_ostream::shl_2(print_str(stream, c"{".as_ptr()), Some(hex));
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    print_str(stream, if i == 0 { c"0x".as_ptr() } else { c", 0x".as_ptr() });
                    basic_ostream::shl_usize(stream, Self::set_element(this, i));
                    i += 1;
                }
                print_str(basic_ostream::shl_2(stream, Some(dec)), c"}".as_ptr());
            }
        }
    }

    pub unsafe fn allocate_on_heap(this: *const Self, factory: *mut Factory) -> Handle<TurboshaftType> {
        if Self::is_range(this) {
            let pair { first: from_high, second: from_low } = uint64_to_high_low(Self::range_from(this));
            let pair { first: to_high, second: to_low } = uint64_to_high_low(Self::range_to(this));
            Handle::<TurboshaftType>::from_handle::<TurboshaftWord64RangeType>(
                Factory::new_turboshaft_word64_range_type(
                    factory,
                    from_high,
                    from_low,
                    to_high,
                    to_low,
                    AllocationType::Young,
                ),
            )
        } else {
            let result =
                Factory::new_turboshaft_word64_set_type(factory, Self::set_size(this) as u32, AllocationType::Young);
            let mut i: i32 = 0;
            while i < Self::set_size(this) {
                let pair { first: high, second: low } = uint64_to_high_low(Self::set_element(this, i));
                TurboshaftWord64SetType::set_elements_high(result.arrow().arrow(), i, high);
                TurboshaftWord64SetType::set_elements_low(result.arrow().arrow(), i, low);
                i += 1;
            }
            Handle::<TurboshaftType>::from_handle::<TurboshaftWord64SetType>(result)
        }
    }
}

impl<const BITS: usize> WordType<BITS> {
    #[inline]
    pub unsafe fn set<T: Copy, const N: usize>(elements: *const SmallVector<T, N>, zone: *mut Zone) -> Self
    where
        Self: Set_2<T>,
    {
        <Self as Set_2<T>>::set(
            vector_of_2::<*const SmallVector<T, N>, ConstVector<T>, *const T, SmallVector<T, N>>(elements),
            zone,
        )
    }

    #[inline]
    pub unsafe fn set_vector<T: Copy>(elements: *const vector<T, allocator<T>>, zone: *mut Zone) -> Self
    where
        Self: Set_2<T>,
    {
        <Self as Set_2<T>>::set(
            vector_of_2::<*const vector<T, allocator<T>>, ConstVector<T>, *const T, vector<T, allocator<T>>>(elements),
            zone,
        )
    }

    /// Checks
    #[inline]
    pub unsafe fn is_range(this: *const Self) -> bool
    where
        Self: SubKind_2,
    {
        matches!(<Self as SubKind_2>::sub_kind(this), WordTypeSubKind::Range)
    }

    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool
    where
        Self: SubKind_2,
    {
        matches!(<Self as SubKind_2>::sub_kind(this), WordTypeSubKind::Set)
    }

    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool { *(*this).base.set_size() == 1 }

    #[inline]
    pub unsafe fn range<T: Copy>(this: *const Self) -> pair<T, T>
    where
        Self: RangeFrom<T> + RangeTo<T>,
    {
        pair::<T, T>::with_u1(<Self as RangeFrom<T>>::range_from(this), <Self as RangeTo<T>>::range_to(this))
    }

    #[inline]
    pub unsafe fn set_size(this: *const Self) -> i32 { *(*this).base.set_size() as i32 }

    #[inline]
    pub unsafe fn set_elements<T: Copy>(this: *const Self) -> ConstVector<T> {
        if Self::set_size(this) <= MAX_INLINE_SET_SIZE {
            ConstVector::<T>::with_data(
                &raw const (*Type::get_payload::<PayloadInlineSet<T>>(this as *const Type)).elements as *const T,
                Self::set_size(this) as usize,
            )
        } else {
            ConstVector::<T>::with_data(
                (*Type::get_payload::<PayloadOutlineSet<T>>(this as *const Type)).array,
                Self::set_size(this) as usize,
            )
        }
    }

    #[inline]
    pub unsafe fn try_get_constant<T: Copy>(this: *const Self) -> optional<T>
    where
        optional<T>: New<nullopt_t, false, (), (), (), false>,
        Self: SetElement_2<T>,
    {
        if !Self::is_constant(this) {
            return <optional<T> as New<nullopt_t, false, (), (), (), false>>::new(NULLOPT);
        }
        optional::from_v(<Self as SetElement_2<T>>::set_element(this, 0))
    }

    #[inline]
    pub unsafe fn construct<Payload: Copy, const N: u8>(
        this: *mut Self,
        sub_kind: WordTypeSubKind,
        set_size: u8,
        payload: *const Payload,
    ) {
        Type::construct_with_kind_and_sub_kind::<Payload>(
            this as *mut Type,
            TypeKind::kind(N),
            sub_kind as u8,
            set_size,
            0,
            0,
            payload,
        );
    }
}

impl WordType<64> {
    #[inline]
    pub unsafe fn new<Payload: Copy>(sub_kind: WordTypeSubKind, set_size: u8, payload: *const Payload) -> Self {
        Self { base: Type::new::<Payload>(WordType::<64>::KIND, sub_kind as u8, set_size, 0, 0, payload) }
    }
}

pub trait Range<T>: Sized {
    unsafe fn range(from: T, to: T, zone: *mut Zone) -> Self;
}

impl Range<u32> for WordType<32> {
    #[inline(always)]
    unsafe fn range(from: u32, to: u32, zone: *mut Zone) -> Self { WordType::<32>::range_with_from(from, to, zone) }
}

impl Range<usize> for WordType<64> {
    #[inline(always)]
    unsafe fn range(from: usize, to: usize, zone: *mut Zone) -> Self { WordType::<64>::range_with_from(from, to, zone) }
}

pub trait Set_3<T>: Sized {
    unsafe fn set(elements: *const vector<T, allocator<T>>, zone: *mut Zone) -> Self;
}

impl<T: Copy, const BITS: usize> Set_3<T> for WordType<BITS>
where
    Self: Set_2<T>,
{
    #[inline(always)]
    unsafe fn set(elements: *const vector<T, allocator<T>>, zone: *mut Zone) -> Self {
        WordType::<BITS>::set_vector::<T>(elements, zone)
    }
}

pub trait Set_2<T>: Sized {
    unsafe fn set(elements: ConstVector<T>, zone: *mut Zone) -> Self;
}

impl Set_2<u32> for WordType<32> {
    #[inline(always)]
    unsafe fn set(elements: ConstVector<u32>, zone: *mut Zone) -> Self {
        WordType::<32>::set_vector_vector(elements, zone)
    }
}

impl Set_2<usize> for WordType<64> {
    #[inline(always)]
    unsafe fn set(elements: ConstVector<usize>, zone: *mut Zone) -> Self {
        WordType::<64>::set_vector_vector(elements, zone)
    }
}

pub trait Constant<T>: Sized {
    unsafe fn constant(constant: T) -> Self;
}

impl Constant<u32> for WordType<32> {
    #[inline(always)]
    unsafe fn constant(constant: u32) -> Self { WordType::<32>::constant(constant) }
}

impl Constant<usize> for WordType<64> {
    #[inline(always)]
    unsafe fn constant(constant: usize) -> Self { WordType::<64>::constant(constant) }
}

pub trait RangeFrom<T>: Sized {
    unsafe fn range_from(this: *const Self) -> T;
}

impl RangeFrom<u32> for WordType<32> {
    #[inline(always)]
    unsafe fn range_from(this: *const Self) -> u32 { WordType::<32>::range_from(this) }
}

impl RangeFrom<usize> for WordType<64> {
    #[inline(always)]
    unsafe fn range_from(this: *const Self) -> usize { WordType::<64>::range_from(this) }
}

pub trait RangeTo<T>: Sized {
    unsafe fn range_to(this: *const Self) -> T;
}

impl RangeTo<u32> for WordType<32> {
    #[inline(always)]
    unsafe fn range_to(this: *const Self) -> u32 { WordType::<32>::range_to(this) }
}

impl RangeTo<usize> for WordType<64> {
    #[inline(always)]
    unsafe fn range_to(this: *const Self) -> usize { WordType::<64>::range_to(this) }
}

pub trait SetElement_2<T>: Sized {
    unsafe fn set_element(this: *const Self, index: i32) -> T;
}

impl SetElement_2<u32> for WordType<32> {
    #[inline(always)]
    unsafe fn set_element(this: *const Self, index: i32) -> u32 { WordType::<32>::set_element(this, index) }
}

impl SetElement_2<usize> for WordType<64> {
    #[inline(always)]
    unsafe fn set_element(this: *const Self, index: i32) -> usize { WordType::<64>::set_element(this, index) }
}

pub trait SubKind_2: Sized {
    unsafe fn sub_kind(this: *const Self) -> WordTypeSubKind;
}

impl SubKind_2 for WordType<32> {
    #[inline(always)]
    unsafe fn sub_kind(this: *const Self) -> WordTypeSubKind { WordType::<32>::sub_kind(this) }
}

impl SubKind_2 for WordType<64> {
    #[inline(always)]
    unsafe fn sub_kind(this: *const Self) -> WordTypeSubKind { WordType::<64>::sub_kind(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatType<const BITS: usize> {
    pub base: Type,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FloatTypeSubKind {
    Range,
    Set,
    OnlySpecialValues,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FloatTypeSpecial {
    NoSpecialValues = 0,
    NaN = 1,
    MinusZero = 2,
}

pub const FLOAT_TYPE_MAX_INLINE_SET_SIZE: i32 = 2;

impl FloatTypeSubKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn sub_kind_32(number: u8) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }

    #[inline(always)]
    pub const fn sub_kind_64(number: u8) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub const FLOAT_TYPE_MAX_SET_SIZE: i32 = 8;

impl<const BITS: usize> FloatType<BITS> {
    /// Constructors
    #[inline]
    pub unsafe fn only_special_values<const N: u8>(special_values: u32) -> Self {
        let mut t = rt::room!(PayloadEmpty);
        {
            rt::local!(v, Self);
            t = PayloadEmpty { dummy: 0 };
            Self::construct_payload_empty::<N>(v, FloatTypeSubKind::OnlySpecialValues, 0, special_values, &raw const t);
            *v
        }
    }

    #[inline]
    pub unsafe fn nan<const N: u8>() -> Self {
        let mut t = rt::room!(PayloadEmpty);
        {
            rt::local!(v, Self);
            t = PayloadEmpty { dummy: 0 };
            Self::construct_payload_empty::<N>(
                v,
                FloatTypeSubKind::OnlySpecialValues,
                0,
                FloatTypeSpecial::NaN as u32,
                &raw const t,
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn minus_zero<const N: u8>() -> Self {
        let mut t = rt::room!(PayloadEmpty);
        {
            rt::local!(v, Self);
            t = PayloadEmpty { dummy: 0 };
            Self::construct_payload_empty::<N>(
                v,
                FloatTypeSubKind::OnlySpecialValues,
                0,
                FloatTypeSpecial::MinusZero as u32,
                &raw const t,
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn set_small_vector<T: Copy>(
        elements: *const SmallVector<T, 16>,
        special_values: u32,
        zone: *mut Zone,
    ) -> Self
    where
        Self: Set<T>,
    {
        <Self as Set<T>>::set(
            vector_of_2::<*const SmallVector<T, 16>, ConstVector<T>, *const T, SmallVector<T, 16>>(elements),
            special_values,
            zone,
        )
    }

    #[inline]
    pub unsafe fn set<T: Copy>(elements: *const vector<T, allocator<T>>, zone: *mut Zone) -> Self
    where
        Self: Set<T>,
    {
        Self::set_u32::<T>(elements, FloatTypeSpecial::NoSpecialValues as u32, zone)
    }

    #[inline]
    pub unsafe fn set_u32<T: Copy>(
        elements: *const vector<T, allocator<T>>,
        special_values: u32,
        zone: *mut Zone,
    ) -> Self
    where
        Self: Set<T>,
    {
        <Self as Set<T>>::set(
            vector_of_2::<*const vector<T, allocator<T>>, ConstVector<T>, *const T, vector<T, allocator<T>>>(elements),
            special_values,
            zone,
        )
    }

    /// Checks
    #[inline]
    pub unsafe fn is_only_special_values(this: *const Self) -> bool
    where
        Self: SubKind,
    {
        matches!(<Self as SubKind>::sub_kind(this), FloatTypeSubKind::OnlySpecialValues)
    }

    #[inline]
    pub unsafe fn is_only_nan(this: *const Self) -> bool
    where
        Self: SubKind,
    {
        Self::is_only_special_values(this) && Self::special_values(this) == FloatTypeSpecial::NaN as u32
    }

    #[inline]
    pub unsafe fn is_only_minus_zero(this: *const Self) -> bool
    where
        Self: SubKind,
    {
        Self::is_only_special_values(this) && Self::special_values(this) == FloatTypeSpecial::MinusZero as u32
    }

    #[inline]
    pub unsafe fn is_range(this: *const Self) -> bool
    where
        Self: SubKind,
    {
        matches!(<Self as SubKind>::sub_kind(this), FloatTypeSubKind::Range)
    }

    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool
    where
        Self: SubKind,
    {
        matches!(<Self as SubKind>::sub_kind(this), FloatTypeSubKind::Set)
    }

    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool {
        *(*this).base.set_size() == 1 && !Self::has_special_values(this)
    }

    #[inline]
    pub unsafe fn special_values(this: *const Self) -> u32 { *(*this).base.bitfield() }

    #[inline]
    pub unsafe fn has_special_values(this: *const Self) -> bool { Self::special_values(this) != 0 }

    #[inline]
    pub unsafe fn has_nan(this: *const Self) -> bool {
        (Self::special_values(this) & FloatTypeSpecial::NaN as u32) != 0
    }

    #[inline]
    pub unsafe fn has_minus_zero(this: *const Self) -> bool {
        (Self::special_values(this) & FloatTypeSpecial::MinusZero as u32) != 0
    }

    #[inline]
    pub unsafe fn range<T: Copy>(this: *const Self) -> pair<T, T>
    where
        Self: RangeMin<T> + RangeMax<T>,
    {
        pair::<T, T>::with_u1(<Self as RangeMin<T>>::range_min(this), <Self as RangeMax<T>>::range_max(this))
    }

    #[inline]
    pub unsafe fn set_size(this: *const Self) -> i32 { *(*this).base.set_size() as i32 }

    #[inline]
    pub unsafe fn set_elements<T: Copy>(this: *const Self) -> ConstVector<T> {
        if Self::set_size(this) <= FLOAT_TYPE_MAX_INLINE_SET_SIZE {
            ConstVector::<T>::with_data(
                &raw const (*Type::get_payload::<PayloadInlineSet<T>>(this as *const Type)).elements as *const T,
                Self::set_size(this) as usize,
            )
        } else {
            ConstVector::<T>::with_data(
                (*Type::get_payload::<PayloadOutlineSet<T>>(this as *const Type)).array,
                Self::set_size(this) as usize,
            )
        }
    }

    #[inline]
    pub unsafe fn try_get_constant<T: Copy>(this: *const Self) -> optional<T>
    where
        optional<T>: New<nullopt_t, false, (), (), (), false>,
        Self: SetElement<T>,
    {
        if !Self::is_constant(this) {
            return <optional<T> as New<nullopt_t, false, (), (), (), false>>::new(NULLOPT);
        }
        optional::from_v(<Self as SetElement<T>>::set_element(this, 0))
    }

    /// Returns the minimium value of a range or set, ignoring any special values
    /// (in contrast to min() above).
    #[inline]
    pub unsafe fn range_or_set_min<T: Copy>(this: *const Self) -> T
    where
        Self: SubKind + RangeMin<T> + SetElement<T>,
    {
        match <Self as SubKind>::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => unreachable!(),
            FloatTypeSubKind::Range => <Self as RangeMin<T>>::range_min(this),
            FloatTypeSubKind::Set => <Self as SetElement<T>>::set_element(this, 0),
        }
    }

    /// Returns the maximum value of a range or set, ignoring any special values
    /// (in contrast to max() above).
    #[inline]
    pub unsafe fn range_or_set_max<T: Copy>(this: *const Self) -> T
    where
        Self: SubKind + RangeMax<T> + SetElement<T>,
    {
        match <Self as SubKind>::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => unreachable!(),
            FloatTypeSubKind::Range => <Self as RangeMax<T>>::range_max(this),
            FloatTypeSubKind::Set => <Self as SetElement<T>>::set_element(this, Self::set_size(this).wrapping_sub(1)),
        }
    }

    #[inline]
    pub unsafe fn range_or_set_minmax<T: Copy>(this: *const Self) -> pair<T, T>
    where
        Self: SubKind + RangeMin<T> + SetElement<T> + RangeMax<T>,
    {
        pair::<T, T>::with_u1(Self::range_or_set_min::<T>(this), Self::range_or_set_max::<T>(this))
    }

    #[inline]
    pub unsafe fn replaced_special_values(t: *const Self, special_values: u32) -> Type
    where
        Self: SubKind,
    {
        if special_values == 0 && Self::is_only_special_values(t) {
            return Type::none();
        }
        let mut result = *t;
        *result.base.bitfield() = special_values;
        result.base
    }

    #[inline]
    pub unsafe fn construct_payload_empty<const N: u8>(
        this: *mut Self,
        sub_kind: FloatTypeSubKind,
        set_size: u8,
        special_values: u32,
        payload: *const PayloadEmpty,
    ) {
        Type::construct_with_kind_and_sub_kind_payload_empty(
            this as *mut Type,
            TypeKind::kind(N),
            sub_kind as u8,
            set_size,
            special_values,
            0,
            payload,
        );
    }

    #[inline]
    pub unsafe fn construct<Payload: Copy, const N: u8>(
        this: *mut Self,
        sub_kind: FloatTypeSubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload,
    ) {
        Type::construct_with_kind_and_sub_kind::<Payload>(
            this as *mut Type,
            TypeKind::kind(N),
            sub_kind as u8,
            set_size,
            special_values,
            0,
            payload,
        );
    }
}

impl FloatType<32> {
    #[inline]
    pub unsafe fn any(special_values: u32) -> Self {
        Self::range_with_min_u32(-f32::INFINITY, f32::INFINITY, special_values, std::ptr::null_mut::<Zone>())
    }

    #[inline]
    pub unsafe fn range_with_min(min: f32, max: f32, zone: *mut Zone) -> Self {
        Self::range_with_min_u32(min, max, FloatTypeSpecial::NoSpecialValues as u32, zone)
    }

    #[inline]
    pub unsafe fn range_with_min_u32(mut min: f32, mut max: f32, mut special_values: u32, zone: *mut Zone) -> Self {
        special_values |= Self::identify_minus_zero(&raw mut min);
        special_values |= Self::identify_minus_zero(&raw mut max);
        if min == max {
            return Self::set_initializer_list(
                initializer_list::<f32> { __begin: &[min] as *const [f32; 1] as *const f32, __size: 1 },
                special_values,
                zone,
            );
        }
        {
            let mut t = rt::room!(PayloadRange<f32>);
            {
                rt::local!(
                    Self,
                    v = Self::construct::<PayloadRange<f32>, { Self::KIND as u8 }>(
                        FloatTypeSubKind::Range,
                        0,
                        special_values,
                        {
                            t = PayloadRange::<f32> { min, max };
                            &raw const t
                        }
                    )
                );
                *v
            }
        }
    }

    #[inline]
    pub unsafe fn set_initializer_list(elements: initializer_list<f32>, special_values: u32, zone: *mut Zone) -> Self {
        Self::set_vector(vector_of_initializer_list::<f32>(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn set_vector(elements: ConstVector<f32>, mut special_values: u32, zone: *mut Zone) -> Self {
        // NaN should be passed via {special_values} rather than {elements}.
        if elements.size() <= FLOAT_TYPE_MAX_INLINE_SET_SIZE as usize {
            // Use inline storage.
            let mut p = rt::room!(PayloadInlineSet<f32>);
            p.elements[0] = *elements.index(0);
            special_values |= Self::identify_minus_zero(&raw mut p.elements[0]);
            if elements.size() > 1 {
                p.elements[1] = *elements.index(1);
                special_values |= Self::identify_minus_zero(&raw mut p.elements[1]);
            }
            {
                rt::local!(
                    Self,
                    v = Self::construct::<PayloadInlineSet<f32>, { Self::KIND as u8 }>(
                        FloatTypeSubKind::Set,
                        elements.size() as u8,
                        special_values,
                        &raw const p
                    )
                );
                *v
            }
        } else {
            // Allocate storage in the zone.
            let mut p = rt::room!(PayloadOutlineSet<f32>);
            p.array = Zone::allocate_array::<f32>(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.index(i);
                special_values |= Self::identify_minus_zero(p.array.add(i));
            }
            {
                rt::local!(
                    Self,
                    v = Self::construct::<PayloadOutlineSet<f32>, { Self::KIND as u8 }>(
                        FloatTypeSubKind::Set,
                        elements.size() as u8,
                        special_values,
                        &raw const p
                    )
                );
                *v
            }
        }
    }

    #[inline]
    pub unsafe fn constant(constant: f32) -> Self {
        Self::set_initializer_list(
            initializer_list::<f32> { __begin: &[constant] as *const [f32; 1] as *const f32, __size: 1 },
            0,
            std::ptr::null_mut::<Zone>(),
        )
    }

    #[inline]
    pub unsafe fn is_any(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_min(this) == -f32::INFINITY && Self::range_max(this) == f32::INFINITY
    }

    /// Accessors
    #[inline]
    pub unsafe fn range_min(this: *const Self) -> f32 {
        (*Type::get_payload::<PayloadRange<f32>>(this as *const Type)).min
    }

    #[inline]
    pub unsafe fn range_max(this: *const Self) -> f32 {
        (*Type::get_payload::<PayloadRange<f32>>(this as *const Type)).max
    }

    #[inline]
    pub unsafe fn set_element(this: *const Self, index: i32) -> f32 {
        *Self::set_elements::<f32>(this).index(index as usize)
    }

    #[inline]
    pub unsafe fn min(this: *const Self) -> f32 {
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0f64 as f32;
                }
                NAN_V_32
            }
            FloatTypeSubKind::Range => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64 as f32, Self::range_min(this));
                }
                Self::range_min(this)
            }
            FloatTypeSubKind::Set => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64 as f32, Self::set_element(this, 0));
                }
                Self::set_element(this, 0)
            }
        }
    }

    #[inline]
    pub unsafe fn max(this: *const Self) -> f32 {
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0f64 as f32;
                }
                NAN_V_32
            }
            FloatTypeSubKind::Range => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64 as f32, Self::range_max(this));
                }
                Self::range_max(this)
            }
            FloatTypeSubKind::Set => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64 as f32, Self::set_element(this, Self::set_size(this).wrapping_sub(1)));
                }
                Self::set_element(this, Self::set_size(this).wrapping_sub(1))
            }
        }
    }

    #[inline]
    pub unsafe fn minmax(this: *const Self) -> pair<f32, f32> {
        pair::<f32, f32>::with_u1(Self::min(this), Self::max(this))
    }

    #[inline]
    pub unsafe fn is_constant_with_value(this: *const Self, value: f32) -> bool {
        if isnan(value) {
            return Self::is_only_nan(this);
        }
        if is_minus_zero(value as f64) {
            return Self::is_only_minus_zero(this);
        }
        let mut c = Self::try_get_constant::<f32>(this);
        if c.to_bool() {
            return *optional::<f32>::deref_mut(&raw mut c) == value;
        }
        false
    }

    /// This helper turns a -0 into a 0 in {value} and returns the
    /// Special::kMinusZero flag in that case. Otherwise the {value} is unchanged
    /// and Special::NoSpecialValues is returned.
    #[inline]
    pub unsafe fn identify_minus_zero(value: *mut f32) -> u32 {
        if is_minus_zero_f32(*value) {
            *value = 0.0;
            return FloatTypeSpecial::MinusZero as u32;
        }
        FloatTypeSpecial::NoSpecialValues as u32
    }

    pub const KIND: TypeKind = TypeKind::Float32;

    #[inline]
    pub unsafe fn sub_kind(this: *const Self) -> FloatTypeSubKind {
        FloatTypeSubKind::sub_kind_32(*(*this).base.sub_kind())
    }

    /// Misc
    pub unsafe fn contains(this: *const Self, value: f32) -> bool {
        if is_minus_zero(value as f64) {
            return Self::has_minus_zero(this);
        }
        if isnan(value) {
            return Self::has_nan(this);
        }
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => false,
            FloatTypeSubKind::Range => Self::range_min(this) <= value && value <= Self::range_max(this),
            FloatTypeSubKind::Set => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) == value {
                        return true;
                    }
                }
                false
            }
        }
    }

    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        if Self::special_values(this) != Self::special_values(other) {
            return false;
        }
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => true,
            FloatTypeSubKind::Range => eq_f32(Self::range::<f32>(this), Self::range::<f32>(other)),
            FloatTypeSubKind::Set => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) != Self::set_element(other, i) {
                        return false;
                    }
                }
                true
            }
        }
    }

    pub unsafe fn is_subtype_of(this: *const Self, other: *const Self) -> bool {
        if (Self::special_values(this) & !Self::special_values(other)) != 0 {
            return false;
        }
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => true,
            FloatTypeSubKind::Range => {
                if !Self::is_range(other) {
                    // This relies on the fact that we don't have singleton ranges.
                    return false;
                }
                Self::range_min(other) <= Self::range_min(this) && Self::range_max(this) <= Self::range_max(other)
            }
            FloatTypeSubKind::Set => match Self::sub_kind(other) {
                FloatTypeSubKind::OnlySpecialValues => false,
                FloatTypeSubKind::Range => {
                    Self::range_min(other) <= Self::min(this) && Self::max(this) <= Self::range_max(other)
                }
                FloatTypeSubKind::Set => {
                    let mut i: i32 = 0;
                    while i < Self::set_size(this) {
                        if !Self::contains(other, Self::set_element(this, i)) {
                            return false;
                        }
                        i += 1;
                    }
                    true
                }
            },
        }
    }

    pub unsafe fn least_upper_bound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        let special_values = Self::special_values(lhs) | Self::special_values(rhs);
        if Self::is_any(lhs) || Self::is_any(rhs) {
            return Self::any(special_values);
        }
        let lhs_finite = Self::is_set(lhs) || Self::is_only_special_values(lhs);
        let rhs_finite = Self::is_set(rhs) || Self::is_only_special_values(rhs);
        if lhs_finite && rhs_finite {
            rt::object!(SmallVector<f32, 16>, result_elements = <SmallVector<f32, 16>>::construct());
            if Self::is_set(lhs) {
                vector_append::<f32>(result_elements, Self::set_elements::<f32>(lhs));
            }
            if Self::is_set(rhs) {
                vector_append::<f32>(result_elements, Self::set_elements::<f32>(rhs));
            }
            if <SmallVector<f32, 16>>::empty(result_elements) {
                return Self::only_special_values::<{ Self::KIND as u8 }>(special_values);
            }
            sort::<SmallVector<f32, 16>, *mut f32>(result_elements);
            let it = unique::<*mut f32>(
                <SmallVector<f32, 16>>::begin(result_elements),
                <SmallVector<f32, 16>>::end(result_elements),
            );
            <SmallVector<f32, 16>>::pop_back(
                result_elements,
                distance::<*mut f32>(it, <SmallVector<f32, 16>>::end(result_elements)) as usize,
            );
            if <SmallVector<f32, 16>>::size(result_elements) <= FLOAT_TYPE_MAX_SET_SIZE as usize {
                return Self::set_small_vector::<f32>(result_elements, special_values, zone);
            }
            return Self::range_with_min_u32(
                *<SmallVector<f32, 16>>::front(result_elements),
                *<SmallVector<f32, 16>>::back(result_elements),
                special_values,
                zone,
            );
        } else if Self::is_only_special_values(lhs) {
            return *Type::as_float_32(&Self::replaced_special_values(rhs, special_values));
        } else if Self::is_only_special_values(rhs) {
            return *Type::as_float_32(&Self::replaced_special_values(lhs, special_values));
        }
        // We need to construct a range.
        let result_min: f32 = rt::min(Self::range_or_set_min::<f32>(lhs), Self::range_or_set_min::<f32>(rhs));
        let result_max: f32 = rt::max(Self::range_or_set_max::<f32>(lhs), Self::range_or_set_max::<f32>(rhs));
        Self::range_with_min_u32(result_min, result_max, special_values, zone)
    }

    pub unsafe fn intersect(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Type {
        let special_values = Self::special_values(lhs) & Self::special_values(rhs);
        if Self::is_any(lhs) {
            return Self::replaced_special_values(rhs, special_values);
        }
        if Self::is_any(rhs) {
            return Self::replaced_special_values(lhs, special_values);
        }
        if Self::is_only_special_values(lhs) || Self::is_only_special_values(rhs) {
            return if special_values != 0 {
                Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
            } else {
                Type::none()
            };
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::object!(SmallVector<f32, 16>, result_elements = <SmallVector<f32, 16>>::construct());
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element(x, i);
                if Self::contains(y, element) {
                    <SmallVector<f32, 16>>::push_back(result_elements, element);
                }
                i += 1;
            }
            if <SmallVector<f32, 16>>::empty(result_elements) {
                return if special_values != 0 {
                    Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
                } else {
                    Type::none()
                };
            }
            return Self::set_small_vector::<f32>(result_elements, special_values, zone).base;
        }
        let result_min: f32 = rt::max(Self::min(lhs), Self::min(rhs));
        let result_max: f32 = rt::min(Self::max(lhs), Self::max(rhs));
        if result_min < result_max {
            return Self::range_with_min_u32(result_min, result_max, special_values, zone).base;
        } else if result_min == result_max {
            return Self::set_initializer_list(
                initializer_list::<f32> { __begin: &[result_min] as *const [f32; 1] as *const f32, __size: 1 },
                special_values,
                zone,
            )
            .base;
        }
        if special_values != 0 {
            Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
        } else {
            Type::none()
        }
    }

    pub unsafe fn print_to(this: *const Self, stream: *mut basic_ostream) {
        let print_specials = PrintToClosure::<32> { this_: this };
        print_str(stream, c"Float32".as_ptr());
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => {
                PrintToClosure::<32>::call(&raw const print_specials, stream);
            }
            FloatTypeSubKind::Range => {
                print_str(
                    basic_ostream::shl_f32(
                        print_str(
                            basic_ostream::shl_f32(print_str(stream, c"[".as_ptr()), Self::range_min(this)),
                            c", ".as_ptr(),
                        ),
                        Self::range_max(this),
                    ),
                    c"]".as_ptr(),
                );
                if Self::has_special_values(this) {
                    print_str(stream, c"|".as_ptr());
                    PrintToClosure::<32>::call(&raw const print_specials, stream);
                }
            }
            FloatTypeSubKind::Set => {
                print_str(stream, c"{".as_ptr());
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if i != 0 {
                        print_str(stream, c", ".as_ptr());
                    }
                    basic_ostream::shl_f32(stream, Self::set_element(this, i));
                    i += 1;
                }
                if Self::has_special_values(this) {
                    print_str(stream, c"}|".as_ptr());
                    PrintToClosure::<32>::call(&raw const print_specials, stream);
                } else {
                    print_str(stream, c"}".as_ptr());
                }
            }
        }
    }

    pub unsafe fn allocate_on_heap(this: *const Self, factory: *mut Factory) -> Handle<TurboshaftType> {
        let padding: u32 = 0;
        let min: f32;
        let max: f32;
        if Self::is_only_special_values(this) {
            min = f32::INFINITY;
            max = -f32::INFINITY;
            Handle::<TurboshaftType>::from_handle::<TurboshaftFloat64RangeType>(
                Factory::new_turboshaft_float64_range_type(
                    factory,
                    Self::special_values(this),
                    padding,
                    min as f64,
                    max as f64,
                    AllocationType::Young,
                ),
            )
        } else if Self::is_range(this) {
            pair { first: min, second: max } = Self::minmax(this);
            Handle::<TurboshaftType>::from_handle::<TurboshaftFloat64RangeType>(
                Factory::new_turboshaft_float64_range_type(
                    factory,
                    Self::special_values(this),
                    padding,
                    min as f64,
                    max as f64,
                    AllocationType::Young,
                ),
            )
        } else {
            let result = Factory::new_turboshaft_float64_set_type(
                factory,
                Self::special_values(this),
                Self::set_size(this) as u32,
                AllocationType::Young,
            );
            let mut i: i32 = 0;
            while i < Self::set_size(this) {
                TurboshaftFloat64SetType::set_elements(result.arrow().arrow(), i, Self::set_element(this, i) as f64);
                i += 1;
            }
            Handle::<TurboshaftType>::from_handle::<TurboshaftFloat64SetType>(result)
        }
    }
}

impl FloatType<64> {
    #[inline]
    pub unsafe fn any(special_values: u32) -> Self {
        Self::range_with_min_u32(-f64::INFINITY, f64::INFINITY, special_values, std::ptr::null_mut::<Zone>())
    }

    #[inline]
    pub unsafe fn range_with_min(min: f64, max: f64, zone: *mut Zone) -> Self {
        Self::range_with_min_u32(min, max, FloatTypeSpecial::NoSpecialValues as u32, zone)
    }

    #[inline]
    pub unsafe fn range_with_min_u32(mut min: f64, mut max: f64, mut special_values: u32, zone: *mut Zone) -> Self {
        special_values |= Self::identify_minus_zero(&raw mut min);
        special_values |= Self::identify_minus_zero(&raw mut max);
        if min == max {
            return Self::set_initializer_list(
                initializer_list::<f64> { __begin: &[min] as *const [f64; 1] as *const f64, __size: 1 },
                special_values,
                zone,
            );
        }
        Self::new::<PayloadRange<f64>>(FloatTypeSubKind::Range, 0, special_values, &PayloadRange::<f64> { min, max })
    }

    #[inline]
    pub unsafe fn set_initializer_list(elements: initializer_list<f64>, special_values: u32, zone: *mut Zone) -> Self {
        Self::set_vector(vector_of_initializer_list::<f64>(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn set_vector(elements: ConstVector<f64>, mut special_values: u32, zone: *mut Zone) -> Self {
        // NaN should be passed via {special_values} rather than {elements}.
        if elements.size() <= FLOAT_TYPE_MAX_INLINE_SET_SIZE as usize {
            // Use inline storage.
            let mut p = rt::room!(PayloadInlineSet<f64>);
            p.elements[0] = *elements.index(0);
            special_values |= Self::identify_minus_zero(&raw mut p.elements[0]);
            if elements.size() > 1 {
                p.elements[1] = *elements.index(1);
                special_values |= Self::identify_minus_zero(&raw mut p.elements[1]);
            }
            Self::new::<PayloadInlineSet<f64>>(
                FloatTypeSubKind::Set,
                elements.size() as u8,
                special_values,
                &raw const p,
            )
        } else {
            // Allocate storage in the zone.
            let mut p = rt::room!(PayloadOutlineSet<f64>);
            p.array = Zone::allocate_array::<f64>(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.index(i);
                special_values |= Self::identify_minus_zero(p.array.add(i));
            }
            {
                rt::local!(
                    Self,
                    v = Self::construct::<PayloadOutlineSet<f64>, { Self::KIND as u8 }>(
                        FloatTypeSubKind::Set,
                        elements.size() as u8,
                        special_values,
                        &raw const p
                    )
                );
                *v
            }
        }
    }

    #[inline]
    pub unsafe fn constant(constant: f64) -> Self {
        Self::set_initializer_list(
            initializer_list::<f64> { __begin: &[constant] as *const [f64; 1] as *const f64, __size: 1 },
            0,
            std::ptr::null_mut::<Zone>(),
        )
    }

    #[inline]
    pub unsafe fn is_any(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_min(this) == -f64::INFINITY && Self::range_max(this) == f64::INFINITY
    }

    #[inline]
    pub unsafe fn range_min(this: *const Self) -> f64 {
        (*Type::get_payload::<PayloadRange<f64>>(this as *const Type)).min
    }

    #[inline]
    pub unsafe fn range_max(this: *const Self) -> f64 {
        (*Type::get_payload::<PayloadRange<f64>>(this as *const Type)).max
    }

    #[inline]
    pub unsafe fn set_element(this: *const Self, index: i32) -> f64 {
        *Self::set_elements::<f64>(this).index(index as usize)
    }

    #[inline]
    pub unsafe fn min(this: *const Self) -> f64 {
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0;
                }
                NAN_V_64
            }
            FloatTypeSubKind::Range => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64, Self::range_min(this));
                }
                Self::range_min(this)
            }
            FloatTypeSubKind::Set => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64, Self::set_element(this, 0));
                }
                Self::set_element(this, 0)
            }
        }
    }

    #[inline]
    pub unsafe fn max(this: *const Self) -> f64 {
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0;
                }
                NAN_V_64
            }
            FloatTypeSubKind::Range => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64, Self::range_max(this));
                }
                Self::range_max(this)
            }
            FloatTypeSubKind::Set => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64, Self::set_element(this, Self::set_size(this).wrapping_sub(1)));
                }
                Self::set_element(this, Self::set_size(this).wrapping_sub(1))
            }
        }
    }

    #[inline]
    pub unsafe fn minmax(this: *const Self) -> pair<f64, f64> {
        pair::<f64, f64>::with_u1(Self::min(this), Self::max(this))
    }

    #[inline]
    pub unsafe fn is_constant_with_value(this: *const Self, value: f64) -> bool {
        if isnan_f64(value) {
            return Self::is_only_nan(this);
        }
        if is_minus_zero(value) {
            return Self::is_only_minus_zero(this);
        }
        let mut c = Self::try_get_constant::<f64>(this);
        if c.to_bool() {
            return *optional::<f64>::deref_mut(&raw mut c) == value;
        }
        false
    }

    #[inline]
    pub unsafe fn identify_minus_zero(value: *mut f64) -> u32 {
        if is_minus_zero_f64(*value) {
            *value = 0.0;
            return FloatTypeSpecial::MinusZero as u32;
        }
        FloatTypeSpecial::NoSpecialValues as u32
    }

    pub const KIND: TypeKind = TypeKind::Float64;

    #[inline]
    pub unsafe fn sub_kind(this: *const Self) -> FloatTypeSubKind {
        FloatTypeSubKind::sub_kind_64(*(*this).base.sub_kind())
    }

    pub unsafe fn contains(this: *const Self, value: f64) -> bool {
        if is_minus_zero(value) {
            return Self::has_minus_zero(this);
        }
        if isnan_f64(value) {
            return Self::has_nan(this);
        }
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => false,
            FloatTypeSubKind::Range => Self::range_min(this) <= value && value <= Self::range_max(this),
            FloatTypeSubKind::Set => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) == value {
                        return true;
                    }
                }
                false
            }
        }
    }

    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        if Self::special_values(this) != Self::special_values(other) {
            return false;
        }
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => true,
            FloatTypeSubKind::Range => eq_f64(Self::range::<f64>(this), Self::range::<f64>(other)),
            FloatTypeSubKind::Set => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) != Self::set_element(other, i) {
                        return false;
                    }
                }
                true
            }
        }
    }

    pub unsafe fn is_subtype_of(this: *const Self, other: *const Self) -> bool {
        if (Self::special_values(this) & !Self::special_values(other)) != 0 {
            return false;
        }
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => true,
            FloatTypeSubKind::Range => {
                if !Self::is_range(other) {
                    // This relies on the fact that we don't have singleton ranges.
                    return false;
                }
                Self::range_min(other) <= Self::range_min(this) && Self::range_max(this) <= Self::range_max(other)
            }
            FloatTypeSubKind::Set => match Self::sub_kind(other) {
                FloatTypeSubKind::OnlySpecialValues => false,
                FloatTypeSubKind::Range => {
                    Self::range_min(other) <= Self::min(this) && Self::max(this) <= Self::range_max(other)
                }
                FloatTypeSubKind::Set => {
                    let mut i: i32 = 0;
                    while i < Self::set_size(this) {
                        if !Self::contains(other, Self::set_element(this, i)) {
                            return false;
                        }
                        i += 1;
                    }
                    true
                }
            },
        }
    }

    pub unsafe fn least_upper_bound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        let special_values = Self::special_values(lhs) | Self::special_values(rhs);
        if Self::is_any(lhs) || Self::is_any(rhs) {
            return Self::any(special_values);
        }
        let lhs_finite = Self::is_set(lhs) || Self::is_only_special_values(lhs);
        let rhs_finite = Self::is_set(rhs) || Self::is_only_special_values(rhs);
        if lhs_finite && rhs_finite {
            rt::object!(SmallVector<f64, 16>, result_elements = <SmallVector<f64, 16>>::construct());
            if Self::is_set(lhs) {
                vector_append::<f64>(result_elements, Self::set_elements::<f64>(lhs));
            }
            if Self::is_set(rhs) {
                vector_append::<f64>(result_elements, Self::set_elements::<f64>(rhs));
            }
            if <SmallVector<f64, 16>>::empty(result_elements) {
                return Self::only_special_values::<{ Self::KIND as u8 }>(special_values);
            }
            sort::<SmallVector<f64, 16>, *mut f64>(result_elements);
            let it = unique::<*mut f64>(
                <SmallVector<f64, 16>>::begin(result_elements),
                <SmallVector<f64, 16>>::end(result_elements),
            );
            <SmallVector<f64, 16>>::pop_back(
                result_elements,
                distance::<*mut f64>(it, <SmallVector<f64, 16>>::end(result_elements)) as usize,
            );
            if <SmallVector<f64, 16>>::size(result_elements) <= FLOAT_TYPE_MAX_SET_SIZE as usize {
                return Self::set_small_vector::<f64>(result_elements, special_values, zone);
            }
            return Self::range_with_min_u32(
                *<SmallVector<f64, 16>>::front(result_elements),
                *<SmallVector<f64, 16>>::back(result_elements),
                special_values,
                zone,
            );
        } else if Self::is_only_special_values(lhs) {
            return *Type::as_float_64(&Self::replaced_special_values(rhs, special_values));
        } else if Self::is_only_special_values(rhs) {
            return *Type::as_float_64(&Self::replaced_special_values(lhs, special_values));
        }
        // We need to construct a range.
        let result_min: f64 = rt::min(Self::range_or_set_min::<f64>(lhs), Self::range_or_set_min::<f64>(rhs));
        let result_max: f64 = rt::max(Self::range_or_set_max::<f64>(lhs), Self::range_or_set_max::<f64>(rhs));
        Self::range_with_min_u32(result_min, result_max, special_values, zone)
    }

    pub unsafe fn intersect(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Type {
        let special_values = Self::special_values(lhs) & Self::special_values(rhs);
        if Self::is_any(lhs) {
            return Self::replaced_special_values(rhs, special_values);
        }
        if Self::is_any(rhs) {
            return Self::replaced_special_values(lhs, special_values);
        }
        if Self::is_only_special_values(lhs) || Self::is_only_special_values(rhs) {
            return if special_values != 0 {
                Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
            } else {
                Type::none()
            };
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::object!(SmallVector<f64, 16>, result_elements = <SmallVector<f64, 16>>::construct());
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element(x, i);
                if Self::contains(y, element) {
                    <SmallVector<f64, 16>>::push_back(result_elements, element);
                }
                i += 1;
            }
            if <SmallVector<f64, 16>>::empty(result_elements) {
                return if special_values != 0 {
                    Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
                } else {
                    Type::none()
                };
            }
            return Self::set_small_vector::<f64>(result_elements, special_values, zone).base;
        }
        let result_min: f64 = rt::max(Self::min(lhs), Self::min(rhs));
        let result_max: f64 = rt::min(Self::max(lhs), Self::max(rhs));
        if result_min < result_max {
            return Self::range_with_min_u32(result_min, result_max, special_values, zone).base;
        } else if result_min == result_max {
            return Self::set_initializer_list(
                initializer_list::<f64> { __begin: &[result_min] as *const [f64; 1] as *const f64, __size: 1 },
                special_values,
                zone,
            )
            .base;
        }
        if special_values != 0 {
            Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
        } else {
            Type::none()
        }
    }

    pub unsafe fn print_to(this: *const Self, stream: *mut basic_ostream) {
        let print_specials = PrintToClosure::<64> { this_: this };
        print_str(stream, c"Float64".as_ptr());
        match Self::sub_kind(this) {
            FloatTypeSubKind::OnlySpecialValues => {
                PrintToClosure::<64>::call(&raw const print_specials, stream);
            }
            FloatTypeSubKind::Range => {
                print_str(
                    basic_ostream::shl_f64(
                        print_str(
                            basic_ostream::shl_f64(print_str(stream, c"[".as_ptr()), Self::range_min(this)),
                            c", ".as_ptr(),
                        ),
                        Self::range_max(this),
                    ),
                    c"]".as_ptr(),
                );
                if Self::has_special_values(this) {
                    print_str(stream, c"|".as_ptr());
                    PrintToClosure::<64>::call(&raw const print_specials, stream);
                }
            }
            FloatTypeSubKind::Set => {
                print_str(stream, c"{".as_ptr());
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if i != 0 {
                        print_str(stream, c", ".as_ptr());
                    }
                    basic_ostream::shl_f64(stream, Self::set_element(this, i));
                    i += 1;
                }
                if Self::has_special_values(this) {
                    print_str(stream, c"}|".as_ptr());
                    PrintToClosure::<64>::call(&raw const print_specials, stream);
                } else {
                    print_str(stream, c"}".as_ptr());
                }
            }
        }
    }

    pub unsafe fn allocate_on_heap(this: *const Self, factory: *mut Factory) -> Handle<TurboshaftType> {
        let padding: u32 = 0;
        let min: f64;
        let max: f64;
        if Self::is_only_special_values(this) {
            min = f64::INFINITY;
            max = -f64::INFINITY;
            Handle::<TurboshaftType>::from_handle::<TurboshaftFloat64RangeType>(
                Factory::new_turboshaft_float64_range_type(
                    factory,
                    Self::special_values(this),
                    padding,
                    min,
                    max,
                    AllocationType::Young,
                ),
            )
        } else if Self::is_range(this) {
            pair { first: min, second: max } = Self::minmax(this);
            Handle::<TurboshaftType>::from_handle::<TurboshaftFloat64RangeType>(
                Factory::new_turboshaft_float64_range_type(
                    factory,
                    Self::special_values(this),
                    padding,
                    min,
                    max,
                    AllocationType::Young,
                ),
            )
        } else {
            let result = Factory::new_turboshaft_float64_set_type(
                factory,
                Self::special_values(this),
                Self::set_size(this) as u32,
                AllocationType::Young,
            );
            let mut i: i32 = 0;
            while i < Self::set_size(this) {
                TurboshaftFloat64SetType::set_elements(result.arrow().arrow(), i, Self::set_element(this, i));
                i += 1;
            }
            Handle::<TurboshaftType>::from_handle::<TurboshaftFloat64SetType>(result)
        }
    }

    #[inline]
    pub unsafe fn new<Payload: Copy>(
        sub_kind: FloatTypeSubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload,
    ) -> Self {
        Self { base: Type::new::<Payload>(FloatType::<64>::KIND, sub_kind as u8, set_size, special_values, 0, payload) }
    }
}

pub trait Any: Sized {
    unsafe fn any(special_values: u32) -> Self;
}

impl Any for FloatType<32> {
    #[inline(always)]
    unsafe fn any(special_values: u32) -> Self { FloatType::<32>::any(special_values) }
}

impl Any for FloatType<64> {
    #[inline(always)]
    unsafe fn any(special_values: u32) -> Self { FloatType::<64>::any(special_values) }
}

pub trait Range_2<T>: Sized {
    unsafe fn range(min: T, max: T, zone: *mut Zone) -> Self;
}

impl Range_2<f32> for FloatType<32> {
    #[inline(always)]
    unsafe fn range(min: f32, max: f32, zone: *mut Zone) -> Self { FloatType::<32>::range_with_min(min, max, zone) }
}

impl Range_2<f64> for FloatType<64> {
    #[inline(always)]
    unsafe fn range(min: f64, max: f64, zone: *mut Zone) -> Self { FloatType::<64>::range_with_min(min, max, zone) }
}

pub trait Range_3<T>: Sized {
    unsafe fn range(min: T, max: T, special_values: u32, zone: *mut Zone) -> Self;
}

impl Range_3<f32> for FloatType<32> {
    #[inline(always)]
    unsafe fn range(min: f32, max: f32, special_values: u32, zone: *mut Zone) -> Self {
        FloatType::<32>::range_with_min_u32(min, max, special_values, zone)
    }
}

impl Range_3<f64> for FloatType<64> {
    #[inline(always)]
    unsafe fn range(min: f64, max: f64, special_values: u32, zone: *mut Zone) -> Self {
        FloatType::<64>::range_with_min_u32(min, max, special_values, zone)
    }
}

pub trait Set_4<T>: Sized {
    unsafe fn set(elements: initializer_list<T>, special_values: u32, zone: *mut Zone) -> Self;
}

impl Set_4<f32> for FloatType<32> {
    #[inline(always)]
    unsafe fn set(elements: initializer_list<f32>, special_values: u32, zone: *mut Zone) -> Self {
        FloatType::<32>::set_initializer_list(elements, special_values, zone)
    }
}

impl Set_4<f64> for FloatType<64> {
    #[inline(always)]
    unsafe fn set(elements: initializer_list<f64>, special_values: u32, zone: *mut Zone) -> Self {
        FloatType::<64>::set_initializer_list(elements, special_values, zone)
    }
}

impl<T: Copy, const BITS: usize> Set_3<T> for FloatType<BITS>
where
    Self: Set<T>,
{
    #[inline(always)]
    unsafe fn set(elements: *const vector<T, allocator<T>>, zone: *mut Zone) -> Self {
        FloatType::<BITS>::set::<T>(elements, zone)
    }
}

pub trait Set<T>: Sized {
    unsafe fn set(elements: ConstVector<T>, special_values: u32, zone: *mut Zone) -> Self;
}

impl Set<f32> for FloatType<32> {
    #[inline(always)]
    unsafe fn set(elements: ConstVector<f32>, special_values: u32, zone: *mut Zone) -> Self {
        FloatType::<32>::set_vector(elements, special_values, zone)
    }
}

impl Set<f64> for FloatType<64> {
    #[inline(always)]
    unsafe fn set(elements: ConstVector<f64>, special_values: u32, zone: *mut Zone) -> Self {
        FloatType::<64>::set_vector(elements, special_values, zone)
    }
}

pub trait Constant_2<T>: Sized {
    unsafe fn constant(constant: T) -> Self;
}

impl Constant_2<f32> for FloatType<32> {
    #[inline(always)]
    unsafe fn constant(constant: f32) -> Self { FloatType::<32>::constant(constant) }
}

impl Constant_2<f64> for FloatType<64> {
    #[inline(always)]
    unsafe fn constant(constant: f64) -> Self { FloatType::<64>::constant(constant) }
}

pub trait RangeMin<T>: Sized {
    unsafe fn range_min(this: *const Self) -> T;
}

impl RangeMin<f32> for FloatType<32> {
    #[inline(always)]
    unsafe fn range_min(this: *const Self) -> f32 { FloatType::<32>::range_min(this) }
}

impl RangeMin<f64> for FloatType<64> {
    #[inline(always)]
    unsafe fn range_min(this: *const Self) -> f64 { FloatType::<64>::range_min(this) }
}

pub trait RangeMax<T>: Sized {
    unsafe fn range_max(this: *const Self) -> T;
}

impl RangeMax<f32> for FloatType<32> {
    #[inline(always)]
    unsafe fn range_max(this: *const Self) -> f32 { FloatType::<32>::range_max(this) }
}

impl RangeMax<f64> for FloatType<64> {
    #[inline(always)]
    unsafe fn range_max(this: *const Self) -> f64 { FloatType::<64>::range_max(this) }
}

pub trait SetElement<T>: Sized {
    unsafe fn set_element(this: *const Self, index: i32) -> T;
}

impl SetElement<f32> for FloatType<32> {
    #[inline(always)]
    unsafe fn set_element(this: *const Self, index: i32) -> f32 { FloatType::<32>::set_element(this, index) }
}

impl SetElement<f64> for FloatType<64> {
    #[inline(always)]
    unsafe fn set_element(this: *const Self, index: i32) -> f64 { FloatType::<64>::set_element(this, index) }
}

pub trait SubKind: Sized {
    unsafe fn sub_kind(this: *const Self) -> FloatTypeSubKind;
}

impl SubKind for FloatType<32> {
    #[inline(always)]
    unsafe fn sub_kind(this: *const Self) -> FloatTypeSubKind { FloatType::<32>::sub_kind(this) }
}

impl SubKind for FloatType<64> {
    #[inline(always)]
    unsafe fn sub_kind(this: *const Self) -> FloatTypeSubKind { FloatType::<64>::sub_kind(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleType {
    pub base: Type,
}

impl TupleType {
    /// Constructors
    #[inline]
    pub unsafe fn tuple_type(element0: *const Type, element1: *const Type, zone: *mut Zone) -> Self {
        let mut p = rt::room!(PayloadOutlineSet<Type>);
        p.array = Zone::allocate_array::<Type>(zone, 2);
        *p.array.add(0) = *element0;
        *p.array.add(1) = *element1;
        {
            rt::local!(v = Self::construct(2, &raw const p));
            *v
        }
    }

    #[inline]
    pub unsafe fn tuple(elements: Vector<Type>, zone: *mut Zone) -> Self {
        let mut p = rt::room!(PayloadOutlineSet<Type>);
        p.array = Zone::allocate_array::<Type>(zone, elements.size());
        for i in 0..elements.size() {
            *p.array.add(i) = *elements.index(i);
        }
        {
            rt::local!(v = Self::construct(elements.size() as u8, &raw const p));
            *v
        }
    }

    /// Accessors
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { *(*this).base.set_size() as i32 }

    #[inline]
    pub unsafe fn element(this: *const Self, index: i32) -> *const Type {
        (*Type::get_payload::<PayloadOutlineSet<Type>>(this as *const Type)).array.offset(index as isize)
    }

    pub const KIND: TypeKind = TypeKind::Tuple;

    #[inline]
    pub unsafe fn construct(this: *mut Self, tuple_size: u8, payload: *const PayloadOutlineSet<Type>) {
        Type::construct_with_kind_and_sub_kind::<PayloadOutlineSet<Type>>(
            this as *mut Type,
            Self::KIND,
            0,
            tuple_size,
            0,
            0,
            payload,
        );
    }
}

impl Type {
    /// Casts
    #[inline]
    pub unsafe fn as_word32(this: *const Self) -> *const WordType<32> { this as *const WordType<32> }

    #[inline]
    pub unsafe fn as_word64(this: *const Self) -> *const WordType<64> { this as *const WordType<64> }

    #[inline]
    pub unsafe fn as_float32(this: *const Self) -> *const FloatType<32> { this as *const FloatType<32> }

    #[inline]
    pub unsafe fn as_float64(this: *const Self) -> *const FloatType<64> { this as *const FloatType<64> }

    #[inline]
    pub unsafe fn as_tuple(this: *const Self) -> *const TupleType { this as *const TupleType }
}

#[inline]
pub unsafe fn print_type_kind(stream: *mut basic_ostream, kind: TypeKind) -> *mut basic_ostream {
    match kind {
        TypeKind::Invalid => print_str(stream, c"Invalid".as_ptr()),
        TypeKind::None => print_str(stream, c"None".as_ptr()),
        TypeKind::Word32 => print_str(stream, c"Word32".as_ptr()),
        TypeKind::Word64 => print_str(stream, c"Word64".as_ptr()),
        TypeKind::Float32 => print_str(stream, c"Float32".as_ptr()),
        TypeKind::Float64 => print_str(stream, c"Float64".as_ptr()),
        TypeKind::Tuple => print_str(stream, c"Tuple".as_ptr()),
        TypeKind::Any => print_str(stream, c"Any".as_ptr()),
    }
}

#[inline]
pub unsafe fn print_type(stream: *mut basic_ostream, type_: *const Type) -> *mut basic_ostream {
    Type::print_to(type_, stream);
    stream
}

impl PrintOpcode<*const Type> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(stream: Self, type_: *const Type) -> Self { print_type(stream, type_) }
}

#[inline]
pub unsafe fn eq(lhs: *const Type, rhs: *const Type) -> bool { Type::equals(lhs, rhs) }

impl Eq for *const Type {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq(lhs, rhs) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashType {
    pub _empty: u8,
}

impl FastHashType {
    #[inline]
    pub unsafe fn call(self, v: *const Type) -> usize {
        // TODO(nicohartmann@): Fix fast_hash for outline payload once this is
        // required.
        unreachable!()
    }
}

pub unsafe fn uint64_to_high_low(value: usize) -> pair<u32, u32> { pair::with_u1((value >> 32) as u32, value as u32) }

impl Type {
    /// Comparison
    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        if *(*this).kind_value() != *(*other).kind_value() {
            return false;
        }
        match *(*this).kind_value() {
            TypeKind::Invalid => unreachable!(),
            TypeKind::None => true,
            TypeKind::Word32 => WordType::<32>::equals(Self::as_word32(this), Self::as_word32(other)),
            TypeKind::Word64 => WordType::<64>::equals(Self::as_word64(this), Self::as_word64(other)),
            TypeKind::Float32 => FloatType::<32>::equals(Self::as_float32(this), Self::as_float32(other)),
            TypeKind::Float64 => FloatType::<64>::equals(Self::as_float64(this), Self::as_float64(other)),
            TypeKind::Tuple => TupleType::equals(Self::as_tuple(this), Self::as_tuple(other)),
            TypeKind::Any => true,
        }
    }

    pub unsafe fn is_subtype_of(this: *const Self, other: *const Self) -> bool {
        if Self::is_any(other) || Self::is_none(this) {
            return true;
        }
        if *(*this).kind_value() != *(*other).kind_value() {
            return false;
        }
        match *(*this).kind_value() {
            TypeKind::Invalid | TypeKind::None => unreachable!(),
            TypeKind::Word32 => WordType::<32>::is_subtype_of(Self::as_word32(this), Self::as_word32(other)),
            TypeKind::Word64 => WordType::<64>::is_subtype_of(Self::as_word64(this), Self::as_word64(other)),
            TypeKind::Float32 => FloatType::<32>::is_subtype_of(Self::as_float32(this), Self::as_float32(other)),
            TypeKind::Float64 => FloatType::<64>::is_subtype_of(Self::as_float64(this), Self::as_float64(other)),
            TypeKind::Tuple => TupleType::is_subtype_of(Self::as_tuple(this), Self::as_tuple(other)),
            TypeKind::Any => unreachable!(),
        }
    }

    /// Printing
    pub unsafe fn print_to(this: *const Self, stream: *mut basic_ostream) {
        match *(*this).kind_value() {
            TypeKind::Invalid => {
                unreachable!();
            }
            TypeKind::None => {
                print_str(stream, c"None".as_ptr());
            }
            TypeKind::Word32 => {
                WordType::<32>::print_to(Self::as_word32(this), stream);
            }
            TypeKind::Word64 => {
                WordType::<64>::print_to(Self::as_word64(this), stream);
            }
            TypeKind::Float32 => {
                FloatType::<32>::print_to(Self::as_float32(this), stream);
            }
            TypeKind::Float64 => {
                FloatType::<64>::print_to(Self::as_float64(this), stream);
            }
            TypeKind::Tuple => {
                TupleType::print_to(Self::as_tuple(this), stream);
            }
            TypeKind::Any => {
                print_str(stream, c"Any".as_ptr());
            }
        }
    }

    pub unsafe fn print(this: *const Self) {
        rt::object!(os = StdoutStream::construct());
        Self::print_to(this, os as *mut basic_ostream);
        print_i8(os as *mut basic_ostream, b'\n' as i8);
    }

    /// Other functions
    pub unsafe fn least_upper_bound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        if Self::is_any(lhs) || Self::is_any(rhs) {
            return Self::any();
        }
        if Self::is_none(lhs) {
            return *rhs;
        }
        if Self::is_none(rhs) {
            return *lhs;
        }
        // TODO(nicohartmann@): We might use more precise types here but currently
        // there is not much benefit in that.
        if Self::kind(lhs) != Self::kind(rhs) {
            return Self::any();
        }
        match Self::kind(lhs) {
            TypeKind::Invalid | TypeKind::None | TypeKind::Any => unreachable!(),
            TypeKind::Word32 => {
                WordType::<32>::least_upper_bound(Self::as_word32(lhs), Self::as_word32(rhs), zone).base
            }
            TypeKind::Word64 => {
                WordType::<64>::least_upper_bound(Self::as_word64(lhs), Self::as_word64(rhs), zone).base
            }
            TypeKind::Float32 => {
                FloatType::<32>::least_upper_bound(Self::as_float32(lhs), Self::as_float32(rhs), zone).base
            }
            TypeKind::Float64 => {
                FloatType::<64>::least_upper_bound(Self::as_float64(lhs), Self::as_float64(rhs), zone).base
            }
            TypeKind::Tuple => TupleType::least_upper_bound(Self::as_tuple(lhs), Self::as_tuple(rhs), zone),
        }
    }

    pub unsafe fn parse_from_string(
        str_: *const basic_string_view<i8, CharTraitsI8>,
        zone: *mut Zone,
    ) -> optional<Self> {
        let mut parser = TypeParser::new(*str_, zone);
        TypeParser::parse(&raw mut parser)
    }

    pub unsafe fn allocate_on_heap(this: *const Self, factory: *mut Factory) -> Handle<TurboshaftType> {
        match *(*this).kind_value() {
            TypeKind::Invalid => unreachable!(),
            TypeKind::None => unimplemented!(),
            TypeKind::Word32 => WordType::<32>::allocate_on_heap(Self::as_word32(this), factory),
            TypeKind::Word64 => WordType::<64>::allocate_on_heap(Self::as_word64(this), factory),
            TypeKind::Float32 => FloatType::<32>::allocate_on_heap(Self::as_float32(this), factory),
            TypeKind::Float64 => FloatType::<64>::allocate_on_heap(Self::as_float64(this), factory),
            TypeKind::Tuple => unimplemented!(),
            TypeKind::Any => unimplemented!(),
        }
    }
}

pub trait IsSubtypeOf: Sized {
    unsafe fn is_subtype_of(this: *const Self, other: *const Self) -> bool;
}

impl IsSubtypeOf for WordType<32> {
    #[inline(always)]
    unsafe fn is_subtype_of(this: *const Self, other: *const Self) -> bool {
        WordType::<32>::is_subtype_of(this, other)
    }
}

impl IsSubtypeOf for WordType<64> {
    #[inline(always)]
    unsafe fn is_subtype_of(this: *const Self, other: *const Self) -> bool {
        WordType::<64>::is_subtype_of(this, other)
    }
}

pub unsafe fn least_upper_bound_from_ranges_32(
    l_from: u32,
    l_to: u32,
    r_from: u32,
    r_to: u32,
    zone: *mut Zone,
) -> WordType<32> {
    let lhs_wrapping = l_to < l_from;
    let rhs_wrapping = r_to < r_from;
    // Case 1: Both ranges non-wrapping
    // lhs ---|XXX|--  --|XXX|---  -|XXXXXX|-  ---|XX|--- -|XX|------
    // rhs -|XXX|----  ----|XXX|-  ---|XX|---  -|XXXXXX|- ------|XX|-
    // ==> -|XXXXX|--  --|XXXXX|-  -|XXXXXX|-  -|XXXXXX|- -|XXXXXXX|-
    if !lhs_wrapping && !rhs_wrapping {
        return WordType::<32>::range_with_from(l_from.min(r_from), l_to.max(r_to), zone);
    }
    // Case 2: Both ranges wrapping
    // lhs XXX|----|XXX   X|---|XXXXXX   XXXXXX|---|X   XX|--|XXXXXX
    // rhs X|---|XXXXXX   XXX|----|XXX   XX|--|XXXXXX   XXXXXX|--|XX
    // ==> XXX|-|XXXXXX   XXX|-|XXXXXX   XXXXXXXXXXXX   XXXXXXXXXXXX
    if lhs_wrapping && rhs_wrapping {
        let from = l_from.min(r_from);
        let to = l_to.max(r_to);
        if to >= from {
            return WordType::<32>::any();
        }
        let result = WordType::<32>::range_with_from(from, to, zone);
        return result;
    }
    if rhs_wrapping {
        return least_upper_bound_from_ranges_32(r_from, r_to, l_from, l_to, zone);
    }
    // Case 3 & 4: lhs is wrapping, rhs is not
    // lhs XXX|----|XXX   XXX|----|XXX   XXXXX|--|XXX   X|-------|XX
    // rhs -------|XX|-   -|XX|-------   ----|XXXXX|-   ---|XX|-----
    // ==> XXX|---|XXXX   XXXX|---|XXX   XXXXXXXXXXXX   XXXXXX|--|XX
    if r_from <= l_to {
        if r_to <= l_to {
            // y covered by x
            return WordType::<32>::range_with_from(l_from, l_to, zone);
        }
        if r_to >= l_from {
            // ex3
            return WordType::<32>::any();
        }
        let result = WordType::<32>::range_with_from(l_from, r_to, zone); // ex 1
        result
    } else if r_to >= l_from {
        if r_from >= l_from {
            // y covered by x
            return WordType::<32>::range_with_from(l_from, l_to, zone);
        }
        let result = WordType::<32>::range_with_from(r_from, l_to, zone); // ex 2
        result
    } else {
        let df = r_from.wrapping_sub(l_to);
        let dt = l_from.wrapping_sub(r_to);
        // ex 4
        let result: WordType<32> = if df > dt {
            WordType::<32>::range_with_from(r_from, l_to, zone)
        } else {
            WordType::<32>::range_with_from(l_from, r_to, zone)
        };
        result
    }
}

pub unsafe fn least_upper_bound_from_ranges_64(
    l_from: usize,
    l_to: usize,
    r_from: usize,
    r_to: usize,
    zone: *mut Zone,
) -> WordType<64> {
    let lhs_wrapping = l_to < l_from;
    let rhs_wrapping = r_to < r_from;
    // Case 1: Both ranges non-wrapping
    // lhs ---|XXX|--  --|XXX|---  -|XXXXXX|-  ---|XX|--- -|XX|------
    // rhs -|XXX|----  ----|XXX|-  ---|XX|---  -|XXXXXX|- ------|XX|-
    // ==> -|XXXXX|--  --|XXXXX|-  -|XXXXXX|-  -|XXXXXX|- -|XXXXXXX|-
    if !lhs_wrapping && !rhs_wrapping {
        return WordType::<64>::range_with_from(l_from.min(r_from), l_to.max(r_to), zone);
    }
    // Case 2: Both ranges wrapping
    // lhs XXX|----|XXX   X|---|XXXXXX   XXXXXX|---|X   XX|--|XXXXXX
    // rhs X|---|XXXXXX   XXX|----|XXX   XX|--|XXXXXX   XXXXXX|--|XX
    // ==> XXX|-|XXXXXX   XXX|-|XXXXXX   XXXXXXXXXXXX   XXXXXXXXXXXX
    if lhs_wrapping && rhs_wrapping {
        let from = l_from.min(r_from);
        let to = l_to.max(r_to);
        if to >= from {
            return WordType::<64>::any();
        }
        let result = WordType::<64>::range_with_from(from, to, zone);
        return result;
    }
    if rhs_wrapping {
        return least_upper_bound_from_ranges_64(r_from, r_to, l_from, l_to, zone);
    }
    // Case 3 & 4: lhs is wrapping, rhs is not
    // lhs XXX|----|XXX   XXX|----|XXX   XXXXX|--|XXX   X|-------|XX
    // rhs -------|XX|-   -|XX|-------   ----|XXXXX|-   ---|XX|-----
    // ==> XXX|---|XXXX   XXXX|---|XXX   XXXXXXXXXXXX   XXXXXX|--|XX
    if r_from <= l_to {
        if r_to <= l_to {
            // y covered by x
            return WordType::<64>::range_with_from(l_from, l_to, zone);
        }
        if r_to >= l_from {
            // ex3
            return WordType::<64>::any();
        }
        let result = WordType::<64>::range_with_from(l_from, r_to, zone); // ex 1
        result
    } else if r_to >= l_from {
        if r_from >= l_from {
            // y covered by x
            return WordType::<64>::range_with_from(l_from, l_to, zone);
        }
        let result = WordType::<64>::range_with_from(r_from, l_to, zone); // ex 2
        result
    } else {
        let df = r_from.wrapping_sub(l_to);
        let dt = l_from.wrapping_sub(r_to);
        // ex 4
        let result: WordType<64> = if df > dt {
            WordType::<64>::range_with_from(r_from, l_to, zone)
        } else {
            WordType::<64>::range_with_from(l_from, r_to, zone)
        };
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintToClosure<const BITS: usize> {
    pub this_: *const FloatType<BITS>,
}

impl<const BITS: usize> PrintToClosure<BITS> {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream) {
        if FloatType::<BITS>::has_nan((*this).this_) {
            print_str(
                print_str(stream, c"NaN".as_ptr()),
                if FloatType::<BITS>::has_minus_zero((*this).this_) {
                    c"|MinusZero".as_ptr()
                } else {
                    rt::EMPTY.as_ptr()
                },
            );
        } else {
            print_str(stream, c"MinusZero".as_ptr());
        }
    }
}

impl TupleType {
    /// Misc
    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        if Self::size(this) != Self::size(other) {
            return false;
        }
        let mut i: i32 = 0;
        while i < Self::size(this) {
            if !Type::equals(Self::element(this, i), Self::element(other, i)) {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn is_subtype_of(this: *const Self, other: *const Self) -> bool {
        if Self::size(this) != Self::size(other) {
            return false;
        }
        let mut i: i32 = 0;
        while i < Self::size(this) {
            if !Type::is_subtype_of(Self::element(this, i), Self::element(other, i)) {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn least_upper_bound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Type {
        if Self::size(lhs) != Self::size(rhs) {
            return Type::any();
        }
        let mut p = rt::room!(PayloadOutlineSet<Type>);
        p.array = Zone::allocate_array::<Type>(zone, Self::size(lhs) as usize);
        let mut i: i32 = 0;
        while i < Self::size(lhs) {
            *p.array.offset(i as isize) = Type::least_upper_bound(Self::element(lhs, i), Self::element(rhs, i), zone);
            i += 1;
        }
        {
            rt::local!(t = Self::construct(Self::size(lhs) as u8, &raw const p));
            (*t).base
        }
    }

    pub unsafe fn print_to(this: *const Self, stream: *mut basic_ostream) {
        print_str(stream, c"(".as_ptr());
        let mut i: i32 = 0;
        while i < Self::size(this) {
            if i != 0 {
                print_str(stream, c", ".as_ptr());
            }
            Type::print_to(Self::element(this, i), stream);
            i += 1;
        }
        print_str(stream, c")".as_ptr());
    }
}
