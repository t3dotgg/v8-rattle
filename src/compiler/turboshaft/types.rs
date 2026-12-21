// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/types.cc, src/compiler/turboshaft/types.h

use crate::imports::nextafter;
use crate::lib::math;
use crate::lib::algorithm::unique;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::iterator::distance;
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, New, __optional_move_assign_base, optional_2, optional_3};
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::container_utils::{sort, vector_append};
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of_initializer_list, vector_of_small_vector, vector_of_vector_2};
use crate::src::common::globals::AllocationType;
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::turboshaft::type_parser;
use crate::src::compiler::turboshaft::operations::EqWithLhs;
use crate::src::compiler::turboshaft::type_parser::{Range, TypeParser};
use crate::src::compiler::turboshaft::typer::Any;
use crate::src::copies::lib::utility::{eq_f32, eq_f64};
use crate::src::handles::handles::Handle_2;
use crate::src::heap::factory::Factory;
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::objects::turboshaft_types::TurboshaftType;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest;
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::{Constant, ConstantF64, IsSubtypeOf};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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
    pub array: Ptr<T>,
}

// DCHECK(!std::isnan(v));
// DCHECK_LT(-std::numeric_limits<T>::infinity(), v);
pub unsafe fn next_smaller_f64(v: f64) -> f64 { nextafter(v, -f64::INFINITY) }

// DCHECK(!std::isnan(v));
// DCHECK_LT(-std::numeric_limits<T>::infinity(), v);
pub unsafe fn next_smaller_f32(v: f32) -> f32 { math::nextafter(v, -f32::INFINITY) }

// DCHECK(!std::isnan(v));
// DCHECK_LT(v, std::numeric_limits<T>::infinity());
pub unsafe fn next_larger(v: f64) -> f64 { nextafter(v, f64::INFINITY) }

// DCHECK_LT(std::numeric_limits<T>::min(), v);
pub unsafe fn next_smaller_u32(v: u32) -> u32 { v.wrapping_sub(1) }

// DCHECK_LT(v, std::numeric_limits<T>::max());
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
    pub unsafe fn kind_value(&self) -> Ptr<TypeKind> { Ptr::new(&raw const self.header as *mut TypeKind) }

    #[inline(always)]
    pub unsafe fn sub_kind(&self) -> Ptr<u8> { Ptr::new(&raw const self.header as *mut u8).add(1) }

    #[inline(always)]
    pub unsafe fn set_size(&self) -> Ptr<u8> { Ptr::new(&raw const self.header as *mut u8).add(2) }

    #[inline(always)]
    pub unsafe fn reserved(&self) -> Ptr<u8> { Ptr::new(&raw const self.header as *mut u8).add(3) }

    #[inline(always)]
    pub unsafe fn bitfield(&self) -> Ptr<u32> { Ptr::new(&raw const self.header as *mut u8).add(4).cast::<u32>() }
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
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Any as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Type {
    #[inline]
    pub unsafe fn construct(&self) { self.construct_with_kind(TypeKind::Invalid); }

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
    pub unsafe fn kind(&self) -> TypeKind { *self.kind_value() }

    #[inline]
    pub unsafe fn is_invalid(&self) -> bool { matches!(*self.kind_value(), TypeKind::Invalid) }

    #[inline]
    pub unsafe fn is_none(&self) -> bool { matches!(*self.kind_value(), TypeKind::None) }

    #[inline]
    pub unsafe fn is_word32(&self) -> bool { matches!(*self.kind_value(), TypeKind::Word32) }

    #[inline]
    pub unsafe fn is_word64(&self) -> bool { matches!(*self.kind_value(), TypeKind::Word64) }

    #[inline]
    pub unsafe fn is_tuple(&self) -> bool { matches!(*self.kind_value(), TypeKind::Tuple) }

    #[inline]
    pub unsafe fn is_any(&self) -> bool { matches!(*self.kind_value(), TypeKind::Any) }

    #[inline]
    pub unsafe fn as_word_32(&self) -> Ptr<Word32Type> { self.as_word32() }

    #[inline]
    pub unsafe fn as_word_64(&self) -> Ptr<Word64Type> { self.as_word64() }

    #[inline]
    pub unsafe fn as_float_32(&self) -> Ptr<Float32Type> { self.as_float32() }

    #[inline]
    pub unsafe fn as_float_64(&self) -> Ptr<Float64Type> { self.as_float64() }

    #[inline]
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        rt::object!(stream = stringstream::construct());
        self.print_to(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        stream.str(ret);
    }

    #[inline]
    pub unsafe fn construct_with_kind_and_sub_kind_payload_empty(
        &self,
        kind: TypeKind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: Ptr<PayloadEmpty>,
    ) {
        *self.kind_value().m() = kind;
        *self.sub_kind().m() = sub_kind;
        *self.set_size().m() = set_size;
        *self.reserved().m() = reserved;
        *self.bitfield().m() = bitfield;
        rt::memcpy_inline(
            self.payload[0].p().cast::<rt::c_void>(),
            payload.cast::<rt::c_void>(),
            size_of::<PayloadEmpty>(),
        );
        rt::memset_inline(
            rt::base_after!(self.payload[0].p(), PayloadEmpty, rt::c_void),
            0i32,
            rt::len(self.payload.p()) * size_of::<usize>() - size_of::<PayloadEmpty>(),
        );
    }

    #[inline]
    pub unsafe fn new<Payload: Copy>(
        kind: TypeKind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: Ptr<Payload>,
    ) -> Self {
        let mut this = Self { header: 0, payload: rt::room!([usize; 2]) };
        *this.kind_value().m() = kind;
        *this.sub_kind().m() = sub_kind;
        *this.set_size().m() = set_size;
        *this.reserved().m() = reserved;
        *this.bitfield().m() = bitfield;
        rt::memcpy_inline(this.payload[0].p().cast::<rt::c_void>(), payload.cast::<rt::c_void>(), size_of::<Payload>());
        this
    }

    #[inline]
    pub unsafe fn construct_with_kind_and_sub_kind<Payload: Copy>(
        &self,
        kind: TypeKind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: Ptr<Payload>,
    ) {
        *self.kind_value().m() = kind;
        *self.sub_kind().m() = sub_kind;
        *self.set_size().m() = set_size;
        *self.reserved().m() = reserved;
        *self.bitfield().m() = bitfield;
        self.m().payload[0] = payload.cast::<usize>().read_unaligned();
        rt::memset_inline(
            rt::base_after!(self.payload[0].p(), Payload, rt::c_void),
            0i32,
            rt::len(self.payload.p()) * size_of::<usize>() - size_of::<Payload>(),
        );
    }

    #[inline]
    pub unsafe fn get_payload<Payload: Copy>(&self) -> Ptr<Payload> { self.payload[0].p().cast() }

    #[inline]
    pub unsafe fn construct_with_kind(&self, kind: TypeKind) {
        self.construct_with_kind_and_sub_kind_payload_empty(kind, 0, 0, 0, 0, Ptr::to(&mut PayloadEmpty { dummy: 0 }));
        rt::dcheck!(matches!(kind, TypeKind::Invalid | TypeKind::None | TypeKind::Any));
    }
}

const _: () = assert!(size_of::<Type>() == 24);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordType<const BITS: usize> {
    pub base: Type,
}

rt::derives!([const BITS: usize] WordType<BITS>, base: Type);

pub type Word32Type = WordType<32>;

pub type Word64Type = WordType<64>;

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
    pub const fn from_raw_32(number: u8) -> Self {
        if number > Self::Set as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }

    #[inline(always)]
    pub const fn from_raw_64(number: u8) -> Self {
        if number > Self::Set as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub const MAX_SET_SIZE: i32 = 8;

impl Word32Type {
    /// Constructors
    #[inline]
    pub unsafe fn any() -> Self { Self::range_with_from(0, u32::MAX, Ptr::null()) }

    #[inline]
    pub unsafe fn range_with_from(from: u32, to: u32, zone: Ptr<Zone>) -> Self {
        // Normalize ranges smaller than {kMaxSetSize} to sets.
        if to >= from {
            // (to - from + 1) <= kMaxSetSize
            if to.wrapping_sub(from) <= (MAX_SET_SIZE - 1) as u32 {
                // Normalizing non-wrapping ranges to a Set.
                rt::object!(SmallVector<u32, 8>, elements = <SmallVector<u32, 8>>::construct());
                for i in from..to {
                    elements.push_back(i);
                }
                elements.push_back(to);
                return Self::set(elements, zone);
            }
        } else {
            // (max - from + 1) + (to + 1) <= kMaxSetSize
            if u32::MAX.wrapping_sub(from).wrapping_add(to) <= (MAX_SET_SIZE - 2) as u32 {
                // Normalizing wrapping ranges to a Set.
                rt::object!(SmallVector<u32, 8>, elements = <SmallVector<u32, 8>>::construct());
                for i in from..u32::MAX {
                    elements.push_back(i);
                }
                elements.push_back(u32::MAX);
                for i in 0..to {
                    elements.push_back(i);
                }
                elements.push_back(to);
                sort::<_, Ptr<u32>>(elements);
                return Self::set(elements, zone);
            }
        }
        let mut t = rt::room!(PayloadRange<u32>);
        rt::local!(
            Self,
            v = Self::construct::<PayloadRange<u32>, { Self::KIND as u8 }>(WordTypeSubKind::Range, 0, {
                t = PayloadRange::<u32> { min: from, max: to };
                t.p()
            })
        );
        *v
    }

    #[inline]
    pub unsafe fn set_initializer_list(elements: initializer_list<u32>, zone: Ptr<Zone>) -> Self {
        Self::set_vector_vector(vector_of_initializer_list(elements), zone)
    }

    #[inline]
    pub unsafe fn set_vector_vector(elements: Vector<u32>, zone: Ptr<Zone>) -> Self {
        // DCHECK(detail::is_unique_and_sorted(elements));
        // DCHECK_IMPLIES(elements.size() > kMaxInlineSetSize, zone != nullptr);
        // DCHECK_GT(elements.size(), 0);
        // DCHECK_LE(elements.size(), kMaxSetSize);
        if elements.size() <= MAX_INLINE_SET_SIZE as usize {
            // Use inline storage.
            let mut p = rt::room!(PayloadInlineSet<u32>);
            // DCHECK_LT(0, elements.size());
            p.elements[0] = *elements.index(0);
            if elements.size() > 1 {
                p.elements[1] = *elements.index(1);
            }
            rt::local!(
                Self,
                v = Self::construct::<PayloadInlineSet<u32>, { Self::KIND as u8 }>(
                    WordTypeSubKind::Set,
                    elements.size() as u8,
                    p.p()
                )
            );
            *v
        } else {
            let mut p = rt::room!(PayloadOutlineSet<u32>);
            p.array = zone.allocate_array::<u32>(elements.size());
            // DCHECK_NOT_NULL(p.array);
            for i in 0..elements.size() {
                *p.array.add(i).m() = *elements.index(i);
            }
            rt::local!(
                Self,
                v = Self::construct::<PayloadOutlineSet<u32>, { Self::KIND as u8 }>(
                    WordTypeSubKind::Set,
                    elements.size() as u8,
                    p.p()
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn constant(constant: u32) -> Self {
        Self::set_initializer_list(initializer_list::of(&[constant]), Ptr::null())
    }

    #[inline]
    pub unsafe fn is_any(&self) -> bool { self.is_range() && self.range_to().wrapping_add(1) == self.range_from() }

    #[inline]
    pub unsafe fn is_wrapping(&self) -> bool { self.is_range() && self.range_from() > self.range_to() }

    /// Accessors
    #[inline]
    // DCHECK(is_range());
    pub unsafe fn range_from(&self) -> u32 { Type::get_payload::<PayloadRange<u32>>(self).min }

    #[inline]
    // DCHECK(is_range());
    pub unsafe fn range_to(&self) -> u32 { Type::get_payload::<PayloadRange<u32>>(self).max }

    #[inline]
    // DCHECK(is_set());
    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, set_size());
    pub unsafe fn set_element(&self, index: i32) -> u32 { *self.set_elements::<u32>().index(index as usize) }

    #[inline]
    pub unsafe fn is_constant_with_value(&self, value: u32) -> bool {
        let c = self.try_get_constant::<u32>();
        if c.to_bool() {
            return *c.deref_mut() == value;
        }
        false
    }

    #[inline]
    pub unsafe fn unsigned_min(&self) -> u32 {
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                if self.is_wrapping() {
                    0
                } else {
                    self.range_from()
                }
            }
            WordTypeSubKind::Set => self.set_element(0),
        }
    }

    #[inline]
    pub unsafe fn unsigned_max(&self) -> u32 {
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                if self.is_wrapping() {
                    u32::MAX
                } else {
                    self.range_to()
                }
            }
            // DCHECK_GE(set_size(), 1);
            WordTypeSubKind::Set => self.set_element(self.set_size().wrapping_sub(1)),
        }
    }

    pub const KIND: TypeKind = TypeKind::Word32;

    #[inline]
    pub unsafe fn sub_kind(&self) -> WordTypeSubKind { WordTypeSubKind::from_raw_32(*self.base.sub_kind()) }

    /// Misc
    pub unsafe fn contains(&self, value: u32) -> bool {
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                if self.is_wrapping() {
                    return self.range_to() >= value || self.range_from() <= value;
                }
                self.range_from() <= value && value <= self.range_to()
            }
            WordTypeSubKind::Set => {
                for i in 0..self.set_size() {
                    if self.set_element(i) == value {
                        return true;
                    }
                }
                false
            }
        }
    }

    pub unsafe fn equals(&self, other: Ptr<Self>) -> bool {
        if self.sub_kind() != other.sub_kind() {
            return false;
        }
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                (self.range_from() == other.range_from() && self.range_to() == other.range_to())
                    || (self.is_any() && other.is_any())
            }
            WordTypeSubKind::Set => {
                if self.set_size() != other.set_size() {
                    return false;
                }
                for i in 0..self.set_size() {
                    if self.set_element(i) != other.set_element(i) {
                        return false;
                    }
                }
                true
            }
        }
    }

    pub unsafe fn is_subtype_of(&self, other: Ptr<Self>) -> bool {
        if other.is_any() {
            return true;
        }
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                if other.is_set() {
                    return false;
                }
                // DCHECK(other.is_range());
                if self.is_wrapping() == other.is_wrapping() {
                    return self.range_from() >= other.range_from() && self.range_to() <= other.range_to();
                }
                !self.is_wrapping() && (self.range_to() <= other.range_to() || self.range_from() >= other.range_from())
            }
            WordTypeSubKind::Set => {
                if other.is_set() && self.set_size() > other.set_size() {
                    return false;
                }
                let mut i: i32 = 0;
                while i < self.set_size() {
                    if !other.contains(self.set_element(i)) {
                        return false;
                    }
                    i += 1;
                }
                true
            }
        }
    }

    pub unsafe fn least_upper_bound(lhs: Ptr<Self>, rhs: Ptr<Self>, zone: Ptr<Zone>) -> Self {
        if lhs.is_set() {
            if !rhs.is_set() {
                if lhs.set_size() == 1 {
                    let e = lhs.set_element(0);
                    if rhs.is_wrapping() {
                        // If {rhs} already contains e, {rhs} is the upper bound.
                        if e <= rhs.range_to() || rhs.range_from() <= e {
                            return *rhs;
                        }
                        return if e.wrapping_sub(rhs.range_to()) < rhs.range_from().wrapping_sub(e) {
                            Self::range_with_from(rhs.range_from(), e, zone)
                        } else {
                            Self::range_with_from(e, rhs.range_to(), zone)
                        };
                    }
                    return Self::range_with_from(e.min(rhs.range_from()), e.max(rhs.range_to()), zone);
                }
                // TODO(nicohartmann@): A wrapping range may be a better fit in some
                // cases.
                return least_upper_bound_from_ranges_32(
                    lhs.unsigned_min(),
                    lhs.unsigned_max(),
                    rhs.range_from(),
                    rhs.range_to(),
                    zone,
                );
            }
            // Both sides are sets. We try to construct the combined set.
            rt::object!(SmallVector<u32, 16>, result_elements = <SmallVector<u32, 16>>::construct());
            vector_append(result_elements, lhs.set_elements::<u32>());
            vector_append(result_elements, rhs.set_elements::<u32>());
            // DCHECK(!result_elements.empty());
            sort::<_, Ptr<u32>>(result_elements);
            let it = unique(result_elements.begin_mut(), result_elements.end_mut());
            result_elements.pop_back(distance(it, result_elements.end_mut()) as usize);
            if result_elements.size() <= MAX_SET_SIZE as usize {
                return Self::set(result_elements, zone);
            }
            // We have to construct a range instead.
            // TODO(nicohartmann@): A wrapping range may be a better fit in some cases.
            return Self::range_with_from(*result_elements.front(), *result_elements.back_mut(), zone);
        } else if rhs.is_set() {
            return Self::least_upper_bound(rhs, lhs, zone);
        }
        // Both sides are ranges.
        least_upper_bound_from_ranges_32(lhs.range_from(), lhs.range_to(), rhs.range_from(), rhs.range_to(), zone)
    }

    pub unsafe fn intersect(lhs: Ptr<Self>, rhs: Ptr<Self>, resolution_mode: ResolutionMode, zone: Ptr<Zone>) -> Type {
        if lhs.is_any() {
            return rhs.base;
        }
        if rhs.is_any() {
            return lhs.base;
        }
        if lhs.is_set() || rhs.is_set() {
            let x: Ptr<Self> = if lhs.is_set() { lhs } else { rhs };
            let y: Ptr<Self> = if lhs.is_set() { rhs } else { lhs };
            rt::object!(SmallVector<u32, 16>, result_elements = <SmallVector<u32, 16>>::construct());
            let mut i: i32 = 0;
            while i < x.set_size() {
                let element = x.set_element(i);
                if y.contains(element) {
                    result_elements.push_back(element);
                }
                i += 1;
            }
            if result_elements.empty() {
                return Type::none();
            }
            // DCHECK(detail::is_unique_and_sorted(result_elements));
            return Self::set(result_elements, zone).base;
        }
        // DCHECK(lhs.is_range() && rhs.is_range());
        let lhs_wrapping = lhs.is_wrapping();
        if !lhs_wrapping && !rhs.is_wrapping() {
            let result_from = lhs.range_from().max(rhs.range_from());
            let result_to = lhs.range_to().min(rhs.range_to());
            return if result_to < result_from {
                Type::none()
            } else {
                Self::range_with_from(result_from, result_to, zone).base
            };
        }
        if lhs_wrapping && rhs.is_wrapping() {
            // Intersection of wrapping ranges:
            // Case 1:
            // lhs: |-------|         |-------------|
            //           lhs_to    lhs_from
            //
            // rhs: |------------|         |--------|
            //                rhs_to    rhs_from
            //
            // res: |-------|              |--------|
            if lhs.range_to() < rhs.range_from() && rhs.range_to() < lhs.range_from() {
                let result_from = lhs.range_from().max(rhs.range_from());
                let result_to = lhs.range_to().min(rhs.range_to());
                let result = Self::range_with_from(result_from, result_to, zone);
                // The result might be optimized to be a Set instead of Range, if it has
                // only a few elements. But if it's Range, then it's a wrapping range.
                // DCHECK_IMPLIES(result.is_range(), result.is_wrapping());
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
                        .wrapping_sub(lhs.range_from())
                        .wrapping_add(1)
                        .wrapping_add(lhs.range_to().wrapping_add(1));
                    let rhs_size: u32 = u32::MAX
                        .wrapping_sub(rhs.range_from())
                        .wrapping_add(1)
                        .wrapping_add(rhs.range_to().wrapping_add(1));
                    if lhs_size < rhs_size {
                        return lhs.base;
                    }
                    if rhs_size < lhs_size {
                        return rhs.base;
                    }
                    return (if lhs.range_from() <= rhs.range_from() { lhs } else { rhs }).base;
                }
                ResolutionMode::GreatestLowerBound => {
                    // The wrapping part [0, min(to1, to2)] U [max(from1, from2), max] is a
                    // valid maximal representable lower bound (under-approximation).
                    return Self::range_with_from(
                        lhs.range_from().max(rhs.range_from()),
                        lhs.range_to().min(rhs.range_to()),
                        zone,
                    )
                    .base;
                }
            }
        }
        let x: Ptr<Self> = if lhs_wrapping { lhs } else { rhs };
        let y: Ptr<Self> = if lhs_wrapping { rhs } else { lhs };
        // DCHECK(x.is_wrapping());
        // DCHECK(!y.is_wrapping());
        let subrange_low = Self::intersect(
            y,
            Ptr::to(&mut Self::range_with_from(0, x.range_to(), zone)),
            ResolutionMode::PreciseOrInvalid,
            zone,
        );
        // DCHECK(!subrange_low.is_invalid());
        let subrange_high = Self::intersect(
            y,
            Ptr::to(&mut Self::range_with_from(x.range_from(), u32::MAX, zone)),
            ResolutionMode::PreciseOrInvalid,
            zone,
        );
        // DCHECK(!subrange_high.is_invalid());
        if subrange_low.is_none() {
            return subrange_high;
        }
        if subrange_high.is_none() {
            return subrange_low;
        }
        let mut s_l = *subrange_low.as_word_32();
        let mut s_h = *subrange_high.as_word_32();
        match resolution_mode {
            ResolutionMode::PreciseOrInvalid => Type::invalid(),
            ResolutionMode::OverApproximate => Self::least_upper_bound(s_l.p(), s_h.p(), zone).base,
            ResolutionMode::GreatestLowerBound => {
                (if s_l.unsigned_max().wrapping_sub(s_l.unsigned_min())
                    < s_h.unsigned_max().wrapping_sub(s_h.unsigned_min())
                {
                    s_h.p()
                } else {
                    s_l.p()
                })
                .base
            }
        }
    }

    pub unsafe fn print_to(&self, stream: Ptr<ostream>) {
        print_str(stream, c"Word32".p());
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                print_str(
                    print_str(
                        print_str(stream, c"[0x".p()).shl_2(Some(hex_plain)).shl_u32(self.range_from()),
                        c", 0x".p(),
                    )
                    .shl_u32(self.range_to())
                    .shl_2(Some(dec_plain)),
                    c"]".p(),
                );
            }
            WordTypeSubKind::Set => {
                print_str(stream, c"{".p()).shl_2(Some(hex_plain));
                let mut i: i32 = 0;
                while i < self.set_size() {
                    print_str(stream, if i == 0 { c"0x".p() } else { c", 0x".p() });
                    stream.shl_u32(self.set_element(i));
                    i += 1;
                }
                print_str(stream.shl_2(Some(dec_plain)), c"}".p());
            }
        }
    }

    pub unsafe fn allocate_on_heap(&self, factory: Ptr<Factory>) -> Handle_2<TurboshaftType> {
        if self.is_range() {
            Handle_2::<TurboshaftType>::from_handle(factory.new_turboshaft_word32_range_type(
                self.range_from(),
                self.range_to(),
                AllocationType::Young,
            ))
        } else {
            // DCHECK(is_set());
            let result = factory.new_turboshaft_word32_set_type(self.set_size() as u32, AllocationType::Young);
            let mut i: i32 = 0;
            while i < self.set_size() {
                result.set_elements(i, self.set_element(i));
                i += 1;
            }
            Handle_2::<TurboshaftType>::from_handle(result)
        }
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn any() -> Self { Self::range_with_from(0, usize::MAX, Ptr::null()) }

    #[inline]
    pub unsafe fn range_with_from(from: usize, to: usize, zone: Ptr<Zone>) -> Self {
        // Normalize ranges smaller than {kMaxSetSize} to sets.
        if to >= from {
            // (to - from + 1) <= kMaxSetSize
            if to.wrapping_sub(from) <= (MAX_SET_SIZE - 1) as usize {
                // Normalizing non-wrapping ranges to a Set.
                rt::object!(SmallVector<usize, 8>, elements = <SmallVector<usize, 8>>::construct());
                for i in from..to {
                    elements.push_back(i);
                }
                elements.push_back(to);
                return Self::set(elements, zone);
            }
        } else {
            // (max - from + 1) + (to + 1) <= kMaxSetSize
            if usize::MAX.wrapping_sub(from).wrapping_add(to) <= (MAX_SET_SIZE - 2) as usize {
                // Normalizing wrapping ranges to a Set.
                rt::object!(SmallVector<usize, 8>, elements = <SmallVector<usize, 8>>::construct());
                for i in from..usize::MAX {
                    elements.push_back(i);
                }
                elements.push_back(usize::MAX);
                for i in 0..to {
                    elements.push_back(i);
                }
                elements.push_back(to);
                sort::<_, Ptr<usize>>(elements);
                return Self::set(elements, zone);
            }
        }
        Self::new(WordTypeSubKind::Range, 0, Ptr::to(&mut PayloadRange::<usize> { min: from, max: to }))
    }

    #[inline]
    pub unsafe fn set_initializer_list(elements: initializer_list<usize>, zone: Ptr<Zone>) -> Self {
        Self::set_vector_vector(vector_of_initializer_list(elements), zone)
    }

    #[inline]
    pub unsafe fn set_vector_vector(elements: Vector<usize>, zone: Ptr<Zone>) -> Self {
        // DCHECK(detail::is_unique_and_sorted(elements));
        // DCHECK_IMPLIES(elements.size() > kMaxInlineSetSize, zone != nullptr);
        // DCHECK_GT(elements.size(), 0);
        // DCHECK_LE(elements.size(), kMaxSetSize);
        if elements.size() <= MAX_INLINE_SET_SIZE as usize {
            // Use inline storage.
            let mut p = rt::room!(PayloadInlineSet<usize>);
            // DCHECK_LT(0, elements.size());
            p.elements[0] = *elements.index(0);
            if elements.size() > 1 {
                p.elements[1] = *elements.index(1);
            }
            Self::new(WordTypeSubKind::Set, elements.size() as u8, p.p())
        } else {
            let mut p = rt::room!(PayloadOutlineSet<usize>);
            p.array = zone.allocate_array::<usize>(elements.size());
            // DCHECK_NOT_NULL(p.array);
            for i in 0..elements.size() {
                *p.array.add(i).m() = *elements.index(i);
            }
            rt::local!(
                Self,
                v = Self::construct::<PayloadOutlineSet<usize>, { Self::KIND as u8 }>(
                    WordTypeSubKind::Set,
                    elements.size() as u8,
                    p.p()
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn constant(constant: usize) -> Self {
        Self::set_initializer_list(initializer_list::of(&[constant]), Ptr::null())
    }

    #[inline]
    pub unsafe fn is_any(&self) -> bool { self.is_range() && self.range_to().wrapping_add(1) == self.range_from() }

    #[inline]
    pub unsafe fn is_wrapping(&self) -> bool { self.is_range() && self.range_from() > self.range_to() }

    #[inline]
    // DCHECK(is_range());
    pub unsafe fn range_from(&self) -> usize { Type::get_payload::<PayloadRange<usize>>(self).min }

    #[inline]
    // DCHECK(is_range());
    pub unsafe fn range_to(&self) -> usize { Type::get_payload::<PayloadRange<usize>>(self).max }

    #[inline]
    // DCHECK(is_set());
    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, set_size());
    pub unsafe fn set_element(&self, index: i32) -> usize { *self.set_elements::<usize>().index(index as usize) }

    #[inline]
    pub unsafe fn is_constant_with_value(&self, value: usize) -> bool {
        let c = self.try_get_constant::<usize>();
        if c.to_bool() {
            return *c.deref_mut() == value;
        }
        false
    }

    #[inline]
    pub unsafe fn unsigned_min(&self) -> usize {
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                if self.is_wrapping() {
                    0
                } else {
                    self.range_from()
                }
            }
            WordTypeSubKind::Set => self.set_element(0),
        }
    }

    #[inline]
    pub unsafe fn unsigned_max(&self) -> usize {
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                if self.is_wrapping() {
                    usize::MAX
                } else {
                    self.range_to()
                }
            }
            // DCHECK_GE(set_size(), 1);
            WordTypeSubKind::Set => self.set_element(self.set_size().wrapping_sub(1)),
        }
    }

    pub const KIND: TypeKind = TypeKind::Word64;

    #[inline]
    pub unsafe fn sub_kind(&self) -> WordTypeSubKind { WordTypeSubKind::from_raw_64(*self.base.sub_kind()) }

    pub unsafe fn contains(&self, value: usize) -> bool {
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                if self.is_wrapping() {
                    return self.range_to() >= value || self.range_from() <= value;
                }
                self.range_from() <= value && value <= self.range_to()
            }
            WordTypeSubKind::Set => {
                for i in 0..self.set_size() {
                    if self.set_element(i) == value {
                        return true;
                    }
                }
                false
            }
        }
    }

    pub unsafe fn equals(&self, other: Ptr<Self>) -> bool {
        if self.sub_kind() != other.sub_kind() {
            return false;
        }
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                (self.range_from() == other.range_from() && self.range_to() == other.range_to())
                    || (self.is_any() && other.is_any())
            }
            WordTypeSubKind::Set => {
                if self.set_size() != other.set_size() {
                    return false;
                }
                for i in 0..self.set_size() {
                    if self.set_element(i) != other.set_element(i) {
                        return false;
                    }
                }
                true
            }
        }
    }

    pub unsafe fn is_subtype_of(&self, other: Ptr<Self>) -> bool {
        if other.is_any() {
            return true;
        }
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                if other.is_set() {
                    return false;
                }
                // DCHECK(other.is_range());
                if self.is_wrapping() == other.is_wrapping() {
                    return self.range_from() >= other.range_from() && self.range_to() <= other.range_to();
                }
                !self.is_wrapping() && (self.range_to() <= other.range_to() || self.range_from() >= other.range_from())
            }
            WordTypeSubKind::Set => {
                if other.is_set() && self.set_size() > other.set_size() {
                    return false;
                }
                let mut i: i32 = 0;
                while i < self.set_size() {
                    if !other.contains(self.set_element(i)) {
                        return false;
                    }
                    i += 1;
                }
                true
            }
        }
    }

    pub unsafe fn least_upper_bound(lhs: Ptr<Self>, rhs: Ptr<Self>, zone: Ptr<Zone>) -> Self {
        if lhs.is_set() {
            if !rhs.is_set() {
                if lhs.set_size() == 1 {
                    let e = lhs.set_element(0);
                    if rhs.is_wrapping() {
                        // If {rhs} already contains e, {rhs} is the upper bound.
                        if e <= rhs.range_to() || rhs.range_from() <= e {
                            return *rhs;
                        }
                        return if e.wrapping_sub(rhs.range_to()) < rhs.range_from().wrapping_sub(e) {
                            Self::range_with_from(rhs.range_from(), e, zone)
                        } else {
                            Self::range_with_from(e, rhs.range_to(), zone)
                        };
                    }
                    return Self::range_with_from(e.min(rhs.range_from()), e.max(rhs.range_to()), zone);
                }
                // TODO(nicohartmann@): A wrapping range may be a better fit in some
                // cases.
                return least_upper_bound_from_ranges_64(
                    lhs.unsigned_min(),
                    lhs.unsigned_max(),
                    rhs.range_from(),
                    rhs.range_to(),
                    zone,
                );
            }
            // Both sides are sets. We try to construct the combined set.
            rt::object!(SmallVector<usize, 16>, result_elements = <SmallVector<usize, 16>>::construct());
            vector_append(result_elements, lhs.set_elements::<usize>());
            vector_append(result_elements, rhs.set_elements::<usize>());
            // DCHECK(!result_elements.empty());
            sort::<_, Ptr<usize>>(result_elements);
            let it = unique(result_elements.begin_mut(), result_elements.end_mut());
            result_elements.pop_back(distance(it, result_elements.end_mut()) as usize);
            if result_elements.size() <= MAX_SET_SIZE as usize {
                return Self::set(result_elements, zone);
            }
            // We have to construct a range instead.
            // TODO(nicohartmann@): A wrapping range may be a better fit in some cases.
            return Self::range_with_from(*result_elements.front(), *result_elements.back_mut(), zone);
        } else if rhs.is_set() {
            return Self::least_upper_bound(rhs, lhs, zone);
        }
        // Both sides are ranges.
        least_upper_bound_from_ranges_64(lhs.range_from(), lhs.range_to(), rhs.range_from(), rhs.range_to(), zone)
    }

    pub unsafe fn intersect(lhs: Ptr<Self>, rhs: Ptr<Self>, resolution_mode: ResolutionMode, zone: Ptr<Zone>) -> Type {
        if lhs.is_any() {
            return rhs.base;
        }
        if rhs.is_any() {
            return lhs.base;
        }
        if lhs.is_set() || rhs.is_set() {
            let x: Ptr<Self> = if lhs.is_set() { lhs } else { rhs };
            let y: Ptr<Self> = if lhs.is_set() { rhs } else { lhs };
            rt::object!(SmallVector<usize, 16>, result_elements = <SmallVector<usize, 16>>::construct());
            let mut i: i32 = 0;
            while i < x.set_size() {
                let element = x.set_element(i);
                if y.contains(element) {
                    result_elements.push_back(element);
                }
                i += 1;
            }
            if result_elements.empty() {
                return Type::none();
            }
            // DCHECK(detail::is_unique_and_sorted(result_elements));
            return Self::set(result_elements, zone).base;
        }
        // DCHECK(lhs.is_range() && rhs.is_range());
        let lhs_wrapping = lhs.is_wrapping();
        if !lhs_wrapping && !rhs.is_wrapping() {
            let result_from = lhs.range_from().max(rhs.range_from());
            let result_to = lhs.range_to().min(rhs.range_to());
            return if result_to < result_from {
                Type::none()
            } else {
                Self::range_with_from(result_from, result_to, zone).base
            };
        }
        if lhs_wrapping && rhs.is_wrapping() {
            // Intersection of wrapping ranges:
            // Case 1:
            // lhs: |-------|         |-------------|
            //           lhs_to    lhs_from
            //
            // rhs: |------------|         |--------|
            //                rhs_to    rhs_from
            //
            // res: |-------|              |--------|
            if lhs.range_to() < rhs.range_from() && rhs.range_to() < lhs.range_from() {
                let result_from = lhs.range_from().max(rhs.range_from());
                let result_to = lhs.range_to().min(rhs.range_to());
                let result = Self::range_with_from(result_from, result_to, zone);
                // The result might be optimized to be a Set instead of Range, if it has
                // only a few elements. But if it's Range, then it's a wrapping range.
                // DCHECK_IMPLIES(result.is_range(), result.is_wrapping());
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
                        .wrapping_sub(lhs.range_from())
                        .wrapping_add(1)
                        .wrapping_add(lhs.range_to().wrapping_add(1));
                    let rhs_size: usize = usize::MAX
                        .wrapping_sub(rhs.range_from())
                        .wrapping_add(1)
                        .wrapping_add(rhs.range_to().wrapping_add(1));
                    if lhs_size < rhs_size {
                        return lhs.base;
                    }
                    if rhs_size < lhs_size {
                        return rhs.base;
                    }
                    return (if lhs.range_from() <= rhs.range_from() { lhs } else { rhs }).base;
                }
                ResolutionMode::GreatestLowerBound => {
                    // The wrapping part [0, min(to1, to2)] U [max(from1, from2), max] is a
                    // valid maximal representable lower bound (under-approximation).
                    return Self::range_with_from(
                        lhs.range_from().max(rhs.range_from()),
                        lhs.range_to().min(rhs.range_to()),
                        zone,
                    )
                    .base;
                }
            }
        }
        let x: Ptr<Self> = if lhs_wrapping { lhs } else { rhs };
        let y: Ptr<Self> = if lhs_wrapping { rhs } else { lhs };
        // DCHECK(x.is_wrapping());
        // DCHECK(!y.is_wrapping());
        let subrange_low = Self::intersect(
            y,
            Ptr::to(&mut Self::range_with_from(0, x.range_to(), zone)),
            ResolutionMode::PreciseOrInvalid,
            zone,
        );
        // DCHECK(!subrange_low.is_invalid());
        let subrange_high = Self::intersect(
            y,
            Ptr::to(&mut Self::range_with_from(x.range_from(), usize::MAX, zone)),
            ResolutionMode::PreciseOrInvalid,
            zone,
        );
        // DCHECK(!subrange_high.is_invalid());
        if subrange_low.is_none() {
            return subrange_high;
        }
        if subrange_high.is_none() {
            return subrange_low;
        }
        let mut s_l = *subrange_low.as_word_64();
        let mut s_h = *subrange_high.as_word_64();
        match resolution_mode {
            ResolutionMode::PreciseOrInvalid => Type::invalid(),
            ResolutionMode::OverApproximate => Self::least_upper_bound(s_l.p(), s_h.p(), zone).base,
            ResolutionMode::GreatestLowerBound => {
                (if s_l.unsigned_max().wrapping_sub(s_l.unsigned_min())
                    < s_h.unsigned_max().wrapping_sub(s_h.unsigned_min())
                {
                    s_h.p()
                } else {
                    s_l.p()
                })
                .base
            }
        }
    }

    pub unsafe fn print_to(&self, stream: Ptr<ostream>) {
        print_str(stream, c"Word64".p());
        match self.sub_kind() {
            WordTypeSubKind::Range => {
                print_str(
                    print_str(
                        print_str(stream, c"[0x".p()).shl_2(Some(hex_plain)).shl_usize(self.range_from()),
                        c", 0x".p(),
                    )
                    .shl_usize(self.range_to())
                    .shl_2(Some(dec_plain)),
                    c"]".p(),
                );
            }
            WordTypeSubKind::Set => {
                print_str(stream, c"{".p()).shl_2(Some(hex_plain));
                let mut i: i32 = 0;
                while i < self.set_size() {
                    print_str(stream, if i == 0 { c"0x".p() } else { c", 0x".p() });
                    stream.shl_usize(self.set_element(i));
                    i += 1;
                }
                print_str(stream.shl_2(Some(dec_plain)), c"}".p());
            }
        }
    }

    pub unsafe fn allocate_on_heap(&self, factory: Ptr<Factory>) -> Handle_2<TurboshaftType> {
        if self.is_range() {
            let pair { first: from_high, second: from_low } = uint64_to_high_low(self.range_from());
            let pair { first: to_high, second: to_low } = uint64_to_high_low(self.range_to());
            Handle_2::<TurboshaftType>::from_handle(factory.new_turboshaft_word64_range_type(
                from_high,
                from_low,
                to_high,
                to_low,
                AllocationType::Young,
            ))
        } else {
            // DCHECK(is_set());
            let result = factory.new_turboshaft_word64_set_type(self.set_size() as u32, AllocationType::Young);
            let mut i: i32 = 0;
            while i < self.set_size() {
                let pair { first: high, second: low } = uint64_to_high_low(self.set_element(i));
                result.set_elements_high(i, high);
                result.set_elements_low(i, low);
                i += 1;
            }
            Handle_2::<TurboshaftType>::from_handle(result)
        }
    }
}

impl<const BITS: usize> WordType<BITS> {
    #[inline]
    pub unsafe fn set<const N: usize, T: Copy>(elements: Ptr<SmallVector<T, N>>, zone: Ptr<Zone>) -> Self
    where
        Self: Set<T>,
    {
        <Self as Set<T>>::set(vector_of_small_vector(elements), zone)
    }

    #[inline]
    pub unsafe fn set_vector<T: Copy>(elements: Ptr<vector<T, allocator<T>>>, zone: Ptr<Zone>) -> Self
    where
        Self: Set<T>,
    {
        <Self as Set<T>>::set(vector_of_vector_2(elements), zone)
    }

    /// Checks
    #[inline]
    pub unsafe fn is_range(&self) -> bool
    where
        Self: SubKind_2,
    {
        matches!(<Self as SubKind_2>::sub_kind(self), WordTypeSubKind::Range)
    }

    #[inline]
    pub unsafe fn is_set(&self) -> bool
    where
        Self: SubKind_2,
    {
        matches!(<Self as SubKind_2>::sub_kind(self), WordTypeSubKind::Set)
    }

    #[inline]
    // DCHECK_EQ(set_size > 0, is_set());
    pub unsafe fn is_constant(&self) -> bool { *self.base.set_size() == 1 }

    #[inline]
    // DCHECK(is_range());
    pub unsafe fn range<T: Copy>(&self) -> pair<T, T>
    where
        Self: RangeFrom<T> + RangeTo<T>,
    {
        pair::with_u1(<Self as RangeFrom<T>>::range_from(self), <Self as RangeTo<T>>::range_to(self))
    }

    #[inline]
    // DCHECK(is_set());
    pub unsafe fn set_size(&self) -> i32 { *self.base.set_size() as i32 }

    #[inline]
    pub unsafe fn set_elements<T: Copy>(&self) -> Vector<T> {
        // DCHECK(is_set());
        if self.set_size() <= MAX_INLINE_SET_SIZE {
            Vector::<T>::with_data(
                self.get_payload::<PayloadInlineSet<T>>().elements.p().cast(),
                self.set_size() as usize,
            )
        } else {
            Vector::with_data(self.get_payload::<PayloadOutlineSet<T>>().array, self.set_size() as usize)
        }
    }

    #[inline]
    pub unsafe fn try_get_constant<T: Copy>(&self) -> optional_2<T>
    where
        __optional_move_assign_base<T>: New,
        Self: SetElement_2<T>,
    {
        if !self.is_constant() {
            return optional_2::<T>::from_nullopt_t(NULLOPT);
        }
        // DCHECK(is_set());
        // DCHECK_EQ(set_size(), 1);
        optional_2::from_value(<Self as SetElement_2<T>>::set_element(self, 0))
    }

    #[inline]
    pub unsafe fn construct<Payload: Copy, const N: u8>(
        &self,
        sub_kind: WordTypeSubKind,
        set_size: u8,
        payload: Ptr<Payload>,
    ) {
        Type::construct_with_kind_and_sub_kind::<Payload>(
            self,
            TypeKind::from_raw(N),
            sub_kind as u8,
            set_size,
            0,
            0,
            payload,
        );
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn new<Payload: Copy>(sub_kind: WordTypeSubKind, set_size: u8, payload: Ptr<Payload>) -> Self {
        Self { base: Type::new(Word64Type::KIND, sub_kind as u8, set_size, 0, 0, payload) }
    }
}

rt::forward!(Word32Type as Range<u32>: range(from: u32, to: u32, zone: Ptr<Zone>) -> Self = Self::range_with_from);
rt::forward!(Word64Type as Range<usize>: range(from: usize, to: usize, zone: Ptr<Zone>) -> Self = Self::range_with_from);

pub trait Set<T>: Sized {
    unsafe fn set(elements: Vector<T>, zone: Ptr<Zone>) -> Self;
}

impl<T: Copy, const BITS: usize> type_parser::Set<T> for WordType<BITS>
where
    Self: Set<T>,
{
    #[inline(always)]
    unsafe fn set(elements: Ptr<vector<T, allocator<T>>>, zone: Ptr<Zone>) -> Self {
        WordType::<BITS>::set_vector::<T>(elements, zone)
    }
}

rt::forward!(Word32Type as Set<u32>: set(elements: Vector<u32>, zone: Ptr<Zone>) -> Self = Self::set_vector_vector);
rt::forward!(Word64Type as Set<usize>: set(elements: Vector<usize>, zone: Ptr<Zone>) -> Self = Self::set_vector_vector);
rt::forward!(Word32Type as Constant<u32>: constant(constant: u32) -> Self = Self::constant);
rt::forward!(Word64Type as Constant<usize>: constant(constant: usize) -> Self = Self::constant);

pub trait SubKind_2: Sized {
    unsafe fn sub_kind(&self) -> WordTypeSubKind;
}

rt::forward!(Word32Type as RangeFrom<u32>: range_from(&self) -> u32 = Self::range_from);
rt::forward!(Word64Type as RangeFrom<usize>: range_from(&self) -> usize = Self::range_from);
rt::forward!(Word32Type as RangeTo<u32>: range_to(&self) -> u32 = Self::range_to);
rt::forward!(Word64Type as RangeTo<usize>: range_to(&self) -> usize = Self::range_to);

pub trait RangeFrom<T>: Sized {
    unsafe fn range_from(&self) -> T;
}

pub trait RangeTo<T>: Sized {
    unsafe fn range_to(&self) -> T;
}

rt::forward!(Word32Type as SetElement_2<u32>: set_element(&self, index: i32) -> u32 = Self::set_element);
rt::forward!(Word64Type as SetElement_2<usize>: set_element(&self, index: i32) -> usize = Self::set_element);

pub trait SetElement_2<T>: Sized {
    unsafe fn set_element(&self, index: i32) -> T;
}

rt::forward!(Word32Type as SubKind_2: sub_kind(&self) -> WordTypeSubKind = Self::sub_kind);
rt::forward!(Word64Type as SubKind_2: sub_kind(&self) -> WordTypeSubKind = Self::sub_kind);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatType<const BITS: usize> {
    pub base: Type,
}

rt::derives!([const BITS: usize] FloatType<BITS>, base: Type);

pub type Float32Type = FloatType<32>;

pub type Float64Type = FloatType<64>;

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
    pub const fn from_raw_32(number: u8) -> Self {
        if number > Self::OnlySpecialValues as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }

    #[inline(always)]
    pub const fn from_raw_64(number: u8) -> Self {
        if number > Self::OnlySpecialValues as u8 {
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
        // DCHECK_NE(0, special_values);
        let mut t = rt::room!(PayloadEmpty);
        rt::local!(
            Self,
            v = Self::construct_payload_empty::<N>(FloatTypeSubKind::OnlySpecialValues, 0, special_values, {
                t = PayloadEmpty { dummy: 0 };
                t.p()
            })
        );
        *v
    }

    #[inline]
    pub unsafe fn nan<const N: u8>() -> Self {
        let mut t = rt::room!(PayloadEmpty);
        rt::local!(
            Self,
            v = Self::construct_payload_empty::<N>(
                FloatTypeSubKind::OnlySpecialValues,
                0,
                FloatTypeSpecial::NaN as u32,
                {
                    t = PayloadEmpty { dummy: 0 };
                    t.p()
                }
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn minus_zero<const N: u8>() -> Self {
        let mut t = rt::room!(PayloadEmpty);
        rt::local!(
            Self,
            v = Self::construct_payload_empty::<N>(
                FloatTypeSubKind::OnlySpecialValues,
                0,
                FloatTypeSpecial::MinusZero as u32,
                {
                    t = PayloadEmpty { dummy: 0 };
                    t.p()
                }
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn set_small_vector<T: Copy>(
        elements: Ptr<SmallVector<T, 16>>,
        special_values: u32,
        zone: Ptr<Zone>,
    ) -> Self
    where
        Self: SetF32<T>,
    {
        <Self as SetF32<T>>::set(vector_of_small_vector(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn set<T: Copy>(elements: Ptr<vector<T, allocator<T>>>, zone: Ptr<Zone>) -> Self
    where
        Self: SetF32<T>,
    {
        Self::set_u32::<T>(elements, FloatTypeSpecial::NoSpecialValues as u32, zone)
    }

    #[inline]
    pub unsafe fn set_u32<T: Copy>(elements: Ptr<vector<T, allocator<T>>>, special_values: u32, zone: Ptr<Zone>) -> Self
    where
        Self: SetF32<T>,
    {
        <Self as SetF32<T>>::set(vector_of_vector_2(elements), special_values, zone)
    }

    /// Checks
    #[inline]
    pub unsafe fn is_only_special_values(&self) -> bool
    where
        Self: SubKind,
    {
        matches!(<Self as SubKind>::sub_kind(self), FloatTypeSubKind::OnlySpecialValues)
    }

    #[inline]
    pub unsafe fn is_only_nan(&self) -> bool
    where
        Self: SubKind,
    {
        self.is_only_special_values() && self.special_values() == FloatTypeSpecial::NaN as u32
    }

    #[inline]
    pub unsafe fn is_only_minus_zero(&self) -> bool
    where
        Self: SubKind,
    {
        self.is_only_special_values() && self.special_values() == FloatTypeSpecial::MinusZero as u32
    }

    #[inline]
    pub unsafe fn is_range(&self) -> bool
    where
        Self: SubKind,
    {
        matches!(<Self as SubKind>::sub_kind(self), FloatTypeSubKind::Range)
    }

    #[inline]
    pub unsafe fn is_set(&self) -> bool
    where
        Self: SubKind,
    {
        matches!(<Self as SubKind>::sub_kind(self), FloatTypeSubKind::Set)
    }

    #[inline]
    // DCHECK_EQ(set_size > 0, is_set());
    pub unsafe fn is_constant(&self) -> bool { *self.base.set_size() == 1 && !self.has_special_values() }

    #[inline]
    pub unsafe fn special_values(&self) -> u32 { *self.bitfield() }

    #[inline]
    pub unsafe fn has_special_values(&self) -> bool { self.special_values() != 0 }

    #[inline]
    pub unsafe fn has_nan(&self) -> bool { (self.special_values() & FloatTypeSpecial::NaN as u32) != 0 }

    #[inline]
    pub unsafe fn has_minus_zero(&self) -> bool { (self.special_values() & FloatTypeSpecial::MinusZero as u32) != 0 }

    #[inline]
    // DCHECK(is_range());
    pub unsafe fn range<T: Copy>(&self) -> pair<T, T>
    where
        Self: RangeMin<T> + RangeMax<T>,
    {
        pair::with_u1(<Self as RangeMin<T>>::range_min(self), <Self as RangeMax<T>>::range_max(self))
    }

    #[inline]
    // DCHECK(is_set());
    pub unsafe fn set_size(&self) -> i32 { *self.base.set_size() as i32 }

    #[inline]
    pub unsafe fn set_elements<T: Copy>(&self) -> Vector<T> {
        // DCHECK(is_set());
        if self.set_size() <= FLOAT_TYPE_MAX_INLINE_SET_SIZE {
            Vector::<T>::with_data(
                self.get_payload::<PayloadInlineSet<T>>().elements.p().cast(),
                self.set_size() as usize,
            )
        } else {
            Vector::with_data(self.get_payload::<PayloadOutlineSet<T>>().array, self.set_size() as usize)
        }
    }

    #[inline]
    pub unsafe fn try_get_constant<T: Copy>(&self) -> optional_2<T>
    where
        __optional_move_assign_base<T>: New,
        Self: SetElement<T>,
    {
        if !self.is_constant() {
            return optional_2::<T>::from_nullopt_t(NULLOPT);
        }
        // DCHECK(is_set());
        // DCHECK_EQ(set_size(), 1);
        optional_2::from_value(<Self as SetElement<T>>::set_element(self, 0))
    }

    /// Returns the minimium value of a range or set, ignoring any special values
    /// (in contrast to min() above).
    #[inline]
    pub unsafe fn range_or_set_min<T: Copy>(&self) -> T
    where
        Self: SubKind + RangeMin<T> + SetElement<T>,
    {
        match <Self as SubKind>::sub_kind(self) {
            FloatTypeSubKind::OnlySpecialValues => unreachable!(),
            FloatTypeSubKind::Range => <Self as RangeMin<T>>::range_min(self),
            FloatTypeSubKind::Set => <Self as SetElement<T>>::set_element(self, 0),
        }
    }

    /// Returns the maximum value of a range or set, ignoring any special values
    /// (in contrast to max() above).
    #[inline]
    pub unsafe fn range_or_set_max<T: Copy>(&self) -> T
    where
        Self: SubKind + RangeMax<T> + SetElement<T>,
    {
        match <Self as SubKind>::sub_kind(self) {
            FloatTypeSubKind::OnlySpecialValues => unreachable!(),
            FloatTypeSubKind::Range => <Self as RangeMax<T>>::range_max(self),
            FloatTypeSubKind::Set => <Self as SetElement<T>>::set_element(self, self.set_size().wrapping_sub(1)),
        }
    }

    #[inline]
    pub unsafe fn range_or_set_minmax<T: Copy>(&self) -> pair<T, T>
    where
        Self: SubKind + RangeMin<T> + SetElement<T> + RangeMax<T>,
    {
        pair::with_u1(self.range_or_set_min::<T>(), self.range_or_set_max::<T>())
    }

    #[inline]
    pub unsafe fn replaced_special_values(t: Ptr<Self>, special_values: u32) -> Type
    where
        Self: SubKind,
    {
        if special_values == 0 && t.is_only_special_values() {
            return Type::none();
        }
        let result = *t;
        *result.bitfield().m() = special_values;
        // DCHECK_EQ(result.bitfield, result.special_values());
        result.base
    }

    #[inline]
    pub unsafe fn construct_payload_empty<const N: u8>(
        &self,
        sub_kind: FloatTypeSubKind,
        set_size: u8,
        special_values: u32,
        payload: Ptr<PayloadEmpty>,
    ) {
        Type::construct_with_kind_and_sub_kind_payload_empty(
            self,
            TypeKind::from_raw(N),
            sub_kind as u8,
            set_size,
            special_values,
            0,
            payload,
        );
        // DCHECK_EQ(special_values & ~(Special::kNaN | Special::kMinusZero), 0);
    }

    #[inline]
    pub unsafe fn construct<Payload: Copy, const N: u8>(
        &self,
        sub_kind: FloatTypeSubKind,
        set_size: u8,
        special_values: u32,
        payload: Ptr<Payload>,
    ) {
        Type::construct_with_kind_and_sub_kind::<Payload>(
            self,
            TypeKind::from_raw(N),
            sub_kind as u8,
            set_size,
            special_values,
            0,
            payload,
        );
        // DCHECK_EQ(special_values & ~(Special::kNaN | Special::kMinusZero), 0);
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn any(special_values: u32) -> Self {
        Self::range_with_min_u32(-f32::INFINITY, f32::INFINITY, special_values, Ptr::null())
    }

    #[inline]
    pub unsafe fn range_with_min(min: f32, max: f32, zone: Ptr<Zone>) -> Self {
        Self::range_with_min_u32(min, max, FloatTypeSpecial::NoSpecialValues as u32, zone)
    }

    #[inline]
    pub unsafe fn range_with_min_u32(mut min: f32, mut max: f32, mut special_values: u32, zone: Ptr<Zone>) -> Self {
        special_values |= Self::identify_minus_zero(min.p());
        special_values |= Self::identify_minus_zero(max.p());
        // DCHECK(!detail::is_float_special_value(min));
        // DCHECK(!detail::is_float_special_value(max));
        // DCHECK_LE(min, max);
        if min == max {
            return Self::set_initializer_list(initializer_list::of(&[min]), special_values, zone);
        }
        let mut t = rt::room!(PayloadRange<f32>);
        rt::local!(
            Self,
            v = Self::construct::<PayloadRange<f32>, { Self::KIND as u8 }>(
                FloatTypeSubKind::Range,
                0,
                special_values,
                {
                    t = PayloadRange::<f32> { min, max };
                    t.p()
                }
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn set_initializer_list(elements: initializer_list<f32>, special_values: u32, zone: Ptr<Zone>) -> Self {
        Self::set_vector(vector_of_initializer_list(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn set_vector(elements: Vector<f32>, mut special_values: u32, zone: Ptr<Zone>) -> Self {
        // DCHECK(detail::is_unique_and_sorted(elements));
        // NaN should be passed via {special_values} rather than {elements}.
        // DCHECK(base::none_of(elements, [](float_t f) { return std::isnan(f); }));
        // DCHECK_IMPLIES(elements.size() > kMaxInlineSetSize, zone != nullptr);
        // DCHECK_GT(elements.size(), 0);
        // DCHECK_LE(elements.size(), kMaxSetSize);
        if elements.size() <= FLOAT_TYPE_MAX_INLINE_SET_SIZE as usize {
            // Use inline storage.
            let mut p = rt::room!(PayloadInlineSet<f32>);
            // DCHECK_LT(0, elements.size());
            p.elements[0] = *elements.index(0);
            special_values |= Self::identify_minus_zero(p.elements[0].p());
            if elements.size() > 1 {
                p.elements[1] = *elements.index(1);
                special_values |= Self::identify_minus_zero(p.elements[1].p());
            }
            rt::local!(
                Self,
                v = Self::construct::<PayloadInlineSet<f32>, { Self::KIND as u8 }>(
                    FloatTypeSubKind::Set,
                    elements.size() as u8,
                    special_values,
                    p.p()
                )
            );
            *v
        } else {
            // Allocate storage in the zone.
            let mut p = rt::room!(PayloadOutlineSet<f32>);
            p.array = zone.allocate_array::<f32>(elements.size());
            // DCHECK_NOT_NULL(p.array);
            for i in 0..elements.size() {
                *p.array.add(i).m() = *elements.index(i);
                special_values |= Self::identify_minus_zero(p.array.add(i));
            }
            rt::local!(
                Self,
                v = Self::construct::<PayloadOutlineSet<f32>, { Self::KIND as u8 }>(
                    FloatTypeSubKind::Set,
                    elements.size() as u8,
                    special_values,
                    p.p()
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn constant(constant: f32) -> Self {
        Self::set_initializer_list(initializer_list::of(&[constant]), 0, Ptr::null())
    }

    #[inline]
    pub unsafe fn is_any(&self) -> bool {
        self.is_range() && self.range_min() == -f32::INFINITY && self.range_max() == f32::INFINITY
    }

    /// Accessors
    #[inline]
    // DCHECK(is_range());
    pub unsafe fn range_min(&self) -> f32 { Type::get_payload::<PayloadRange<f32>>(self).min }

    #[inline]
    // DCHECK(is_range());
    pub unsafe fn range_max(&self) -> f32 { Type::get_payload::<PayloadRange<f32>>(self).max }

    #[inline]
    // DCHECK(is_set());
    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, set_size());
    pub unsafe fn set_element(&self, index: i32) -> f32 { *self.set_elements::<f32>().index(index as usize) }

    #[inline]
    pub unsafe fn min(&self) -> f32 {
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => {
                if self.has_minus_zero() {
                    return -0.0f64 as f32;
                }
                // DCHECK(is_only_nan());
                NAN_V_32
            }
            FloatTypeSubKind::Range => {
                if self.has_minus_zero() {
                    return rt::min(-0.0f64 as f32, self.range_min());
                }
                self.range_min()
            }
            FloatTypeSubKind::Set => {
                if self.has_minus_zero() {
                    return rt::min(-0.0f64 as f32, self.set_element(0));
                }
                self.set_element(0)
            }
        }
    }

    #[inline]
    pub unsafe fn max(&self) -> f32 {
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => {
                if self.has_minus_zero() {
                    return -0.0f64 as f32;
                }
                // DCHECK(is_only_nan());
                NAN_V_32
            }
            FloatTypeSubKind::Range => {
                if self.has_minus_zero() {
                    return rt::max(-0.0f64 as f32, self.range_max());
                }
                self.range_max()
            }
            FloatTypeSubKind::Set => {
                if self.has_minus_zero() {
                    return rt::max(-0.0f64 as f32, self.set_element(self.set_size().wrapping_sub(1)));
                }
                self.set_element(self.set_size().wrapping_sub(1))
            }
        }
    }

    #[inline]
    pub unsafe fn minmax(&self) -> pair<f32, f32> { pair::with_u1(self.min(), self.max()) }

    #[inline]
    pub unsafe fn is_constant_with_value(&self, value: f32) -> bool {
        if isnan(value) {
            return self.is_only_nan();
        }
        if is_minus_zero(value as f64) {
            return self.is_only_minus_zero();
        }
        let c = self.try_get_constant::<f32>();
        if c.to_bool() {
            return *c.deref_mut() == value;
        }
        false
    }

    /// This helper turns a -0 into a 0 in {value} and returns the
    /// Special::kMinusZero flag in that case. Otherwise the {value} is unchanged
    /// and Special::NoSpecialValues is returned.
    #[inline]
    pub unsafe fn identify_minus_zero(value: Ptr<f32>) -> u32 {
        if is_minus_zero_f32(*value) {
            *value.m() = 0.0;
            return FloatTypeSpecial::MinusZero as u32;
        }
        FloatTypeSpecial::NoSpecialValues as u32
    }

    pub const KIND: TypeKind = TypeKind::Float32;

    #[inline]
    pub unsafe fn sub_kind(&self) -> FloatTypeSubKind { FloatTypeSubKind::from_raw_32(*self.base.sub_kind()) }

    /// Misc
    pub unsafe fn contains(&self, value: f32) -> bool {
        if is_minus_zero(value as f64) {
            return self.has_minus_zero();
        }
        if isnan(value) {
            return self.has_nan();
        }
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => false,
            FloatTypeSubKind::Range => self.range_min() <= value && value <= self.range_max(),
            FloatTypeSubKind::Set => {
                for i in 0..self.set_size() {
                    if self.set_element(i) == value {
                        return true;
                    }
                }
                false
            }
        }
    }

    pub unsafe fn equals(&self, other: Ptr<Self>) -> bool {
        if self.sub_kind() != other.sub_kind() {
            return false;
        }
        if self.special_values() != other.special_values() {
            return false;
        }
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => true,
            FloatTypeSubKind::Range => eq_f32(self.range::<f32>(), other.range::<f32>()),
            FloatTypeSubKind::Set => {
                if self.set_size() != other.set_size() {
                    return false;
                }
                for i in 0..self.set_size() {
                    if self.set_element(i) != other.set_element(i) {
                        return false;
                    }
                }
                true
            }
        }
    }

    pub unsafe fn is_subtype_of(&self, other: Ptr<Self>) -> bool {
        if (self.special_values() & !other.special_values()) != 0 {
            return false;
        }
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => true,
            FloatTypeSubKind::Range => {
                if !other.is_range() {
                    // This relies on the fact that we don't have singleton ranges.
                    // DCHECK_NE(range_min(), range_max());
                    return false;
                }
                other.range_min() <= self.range_min() && self.range_max() <= other.range_max()
            }
            FloatTypeSubKind::Set => match other.sub_kind() {
                FloatTypeSubKind::OnlySpecialValues => false,
                FloatTypeSubKind::Range => other.range_min() <= self.min() && self.max() <= other.range_max(),
                FloatTypeSubKind::Set => {
                    let mut i: i32 = 0;
                    while i < self.set_size() {
                        if !other.contains(self.set_element(i)) {
                            return false;
                        }
                        i += 1;
                    }
                    true
                }
            },
        }
    }

    pub unsafe fn least_upper_bound(lhs: Ptr<Self>, rhs: Ptr<Self>, zone: Ptr<Zone>) -> Self {
        let special_values = lhs.special_values() | rhs.special_values();
        if lhs.is_any() || rhs.is_any() {
            return Self::any(special_values);
        }
        let lhs_finite = lhs.is_set() || lhs.is_only_special_values();
        let rhs_finite = rhs.is_set() || rhs.is_only_special_values();
        if lhs_finite && rhs_finite {
            rt::object!(SmallVector<f32, 16>, result_elements = <SmallVector<f32, 16>>::construct());
            if lhs.is_set() {
                vector_append(result_elements, lhs.set_elements::<f32>());
            }
            if rhs.is_set() {
                vector_append(result_elements, rhs.set_elements::<f32>());
            }
            if result_elements.empty() {
                return Self::only_special_values::<{ Self::KIND as u8 }>(special_values);
            }
            sort::<_, Ptr<f32>>(result_elements);
            let it = unique(result_elements.begin_mut(), result_elements.end_mut());
            result_elements.pop_back(distance(it, result_elements.end_mut()) as usize);
            if result_elements.size() <= FLOAT_TYPE_MAX_SET_SIZE as usize {
                return Self::set_small_vector(result_elements, special_values, zone);
            }
            return Self::range_with_min_u32(
                *result_elements.front(),
                *result_elements.back_mut(),
                special_values,
                zone,
            );
        } else if lhs.is_only_special_values() {
            return *Self::replaced_special_values(rhs, special_values).as_float_32();
        } else if rhs.is_only_special_values() {
            return *Self::replaced_special_values(lhs, special_values).as_float_32();
        }
        // We need to construct a range.
        let result_min: f32 = rt::min(lhs.range_or_set_min::<f32>(), rhs.range_or_set_min::<f32>());
        let result_max: f32 = rt::max(lhs.range_or_set_max::<f32>(), rhs.range_or_set_max::<f32>());
        Self::range_with_min_u32(result_min, result_max, special_values, zone)
    }

    pub unsafe fn intersect(lhs: Ptr<Self>, rhs: Ptr<Self>, zone: Ptr<Zone>) -> Type {
        let special_values = lhs.special_values() & rhs.special_values();
        if lhs.is_any() {
            return Self::replaced_special_values(rhs, special_values);
        }
        if rhs.is_any() {
            return Self::replaced_special_values(lhs, special_values);
        }
        if lhs.is_only_special_values() || rhs.is_only_special_values() {
            return if special_values != 0 {
                Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
            } else {
                Type::none()
            };
        }
        if lhs.is_set() || rhs.is_set() {
            let x: Ptr<Self> = if lhs.is_set() { lhs } else { rhs };
            let y: Ptr<Self> = if lhs.is_set() { rhs } else { lhs };
            rt::object!(SmallVector<f32, 16>, result_elements = <SmallVector<f32, 16>>::construct());
            let mut i: i32 = 0;
            while i < x.set_size() {
                let element = x.set_element(i);
                if y.contains(element) {
                    result_elements.push_back(element);
                }
                i += 1;
            }
            if result_elements.empty() {
                return if special_values != 0 {
                    Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
                } else {
                    Type::none()
                };
            }
            return Self::set_small_vector(result_elements, special_values, zone).base;
        }
        // DCHECK(lhs.is_range() && rhs.is_range());
        let result_min: f32 = rt::max(lhs.min(), rhs.min());
        let result_max: f32 = rt::min(lhs.max(), rhs.max());
        if result_min < result_max {
            return Self::range_with_min_u32(result_min, result_max, special_values, zone).base;
        } else if result_min == result_max {
            return Self::set_initializer_list(initializer_list::of(&[result_min]), special_values, zone).base;
        }
        if special_values != 0 {
            Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
        } else {
            Type::none()
        }
    }

    pub unsafe fn print_to(&self, stream: Ptr<ostream>) {
        let print_specials = PrintToClosure::<32> { this_: self.p() };
        print_str(stream, c"Float32".p());
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => {
                print_specials.call(stream);
            }
            FloatTypeSubKind::Range => {
                print_str(
                    print_str(print_str(stream, c"[".p()).shl_f32(self.range_min()), c", ".p())
                        .shl_f32(self.range_max()),
                    c"]".p(),
                );
                if self.has_special_values() {
                    print_str(stream, c"|".p());
                    print_specials.call(stream);
                }
            }
            FloatTypeSubKind::Set => {
                print_str(stream, c"{".p());
                let mut i: i32 = 0;
                while i < self.set_size() {
                    if i != 0 {
                        print_str(stream, c", ".p());
                    }
                    stream.shl_f32(self.set_element(i));
                    i += 1;
                }
                if self.has_special_values() {
                    print_str(stream, c"}|".p());
                    print_specials.call(stream);
                } else {
                    print_str(stream, c"}".p());
                }
            }
        }
    }

    pub unsafe fn allocate_on_heap(&self, factory: Ptr<Factory>) -> Handle_2<TurboshaftType> {
        let padding: u32 = 0;
        let min: f32;
        let max: f32;
        if self.is_only_special_values() {
            min = f32::INFINITY;
            max = -f32::INFINITY;
            Handle_2::<TurboshaftType>::from_handle(factory.new_turboshaft_float64_range_type(
                self.special_values(),
                padding,
                min as f64,
                max as f64,
                AllocationType::Young,
            ))
        } else if self.is_range() {
            pair { first: min, second: max } = self.minmax();
            Handle_2::<TurboshaftType>::from_handle(factory.new_turboshaft_float64_range_type(
                self.special_values(),
                padding,
                min as f64,
                max as f64,
                AllocationType::Young,
            ))
        } else {
            // DCHECK(is_set());
            let result = factory.new_turboshaft_float64_set_type(
                self.special_values(),
                self.set_size() as u32,
                AllocationType::Young,
            );
            let mut i: i32 = 0;
            while i < self.set_size() {
                result.set_elements(i, self.set_element(i) as f64);
                i += 1;
            }
            Handle_2::<TurboshaftType>::from_handle(result)
        }
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn any(special_values: u32) -> Self {
        Self::range_with_min_u32(-f64::INFINITY, f64::INFINITY, special_values, Ptr::null())
    }

    #[inline]
    pub unsafe fn range_with_min(min: f64, max: f64, zone: Ptr<Zone>) -> Self {
        Self::range_with_min_u32(min, max, FloatTypeSpecial::NoSpecialValues as u32, zone)
    }

    #[inline]
    pub unsafe fn range_with_min_u32(mut min: f64, mut max: f64, mut special_values: u32, zone: Ptr<Zone>) -> Self {
        special_values |= Self::identify_minus_zero(min.p());
        special_values |= Self::identify_minus_zero(max.p());
        // DCHECK(!detail::is_float_special_value(min));
        // DCHECK(!detail::is_float_special_value(max));
        // DCHECK_LE(min, max);
        if min == max {
            return Self::set_initializer_list(initializer_list::of(&[min]), special_values, zone);
        }
        Self::new(FloatTypeSubKind::Range, 0, special_values, Ptr::to(&mut PayloadRange::<f64> { min, max }))
    }

    #[inline]
    pub unsafe fn set_initializer_list(elements: initializer_list<f64>, special_values: u32, zone: Ptr<Zone>) -> Self {
        Self::set_vector(vector_of_initializer_list(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn set_vector(elements: Vector<f64>, mut special_values: u32, zone: Ptr<Zone>) -> Self {
        // DCHECK(detail::is_unique_and_sorted(elements));
        // NaN should be passed via {special_values} rather than {elements}.
        // DCHECK(base::none_of(elements, [](float_t f) { return std::isnan(f); }));
        // DCHECK_IMPLIES(elements.size() > kMaxInlineSetSize, zone != nullptr);
        // DCHECK_GT(elements.size(), 0);
        // DCHECK_LE(elements.size(), kMaxSetSize);
        if elements.size() <= FLOAT_TYPE_MAX_INLINE_SET_SIZE as usize {
            // Use inline storage.
            let mut p = rt::room!(PayloadInlineSet<f64>);
            // DCHECK_LT(0, elements.size());
            p.elements[0] = *elements.index(0);
            special_values |= Self::identify_minus_zero(p.elements[0].p());
            if elements.size() > 1 {
                p.elements[1] = *elements.index(1);
                special_values |= Self::identify_minus_zero(p.elements[1].p());
            }
            Self::new(FloatTypeSubKind::Set, elements.size() as u8, special_values, p.p())
        } else {
            // Allocate storage in the zone.
            let mut p = rt::room!(PayloadOutlineSet<f64>);
            p.array = zone.allocate_array::<f64>(elements.size());
            // DCHECK_NOT_NULL(p.array);
            for i in 0..elements.size() {
                *p.array.add(i).m() = *elements.index(i);
                special_values |= Self::identify_minus_zero(p.array.add(i));
            }
            rt::local!(
                Self,
                v = Self::construct::<PayloadOutlineSet<f64>, { Self::KIND as u8 }>(
                    FloatTypeSubKind::Set,
                    elements.size() as u8,
                    special_values,
                    p.p()
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn constant(constant: f64) -> Self {
        Self::set_initializer_list(initializer_list::of(&[constant]), 0, Ptr::null())
    }

    #[inline]
    pub unsafe fn is_any(&self) -> bool {
        self.is_range() && self.range_min() == -f64::INFINITY && self.range_max() == f64::INFINITY
    }

    #[inline]
    // DCHECK(is_range());
    pub unsafe fn range_min(&self) -> f64 { Type::get_payload::<PayloadRange<f64>>(self).min }

    #[inline]
    // DCHECK(is_range());
    pub unsafe fn range_max(&self) -> f64 { Type::get_payload::<PayloadRange<f64>>(self).max }

    #[inline]
    // DCHECK(is_set());
    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, set_size());
    pub unsafe fn set_element(&self, index: i32) -> f64 { *self.set_elements::<f64>().index(index as usize) }

    #[inline]
    pub unsafe fn min(&self) -> f64 {
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => {
                if self.has_minus_zero() {
                    return -0.0;
                }
                // DCHECK(is_only_nan());
                NAN_V_64
            }
            FloatTypeSubKind::Range => {
                if self.has_minus_zero() {
                    return rt::min(-0.0f64, self.range_min());
                }
                self.range_min()
            }
            FloatTypeSubKind::Set => {
                if self.has_minus_zero() {
                    return rt::min(-0.0f64, self.set_element(0));
                }
                self.set_element(0)
            }
        }
    }

    #[inline]
    pub unsafe fn max(&self) -> f64 {
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => {
                if self.has_minus_zero() {
                    return -0.0;
                }
                // DCHECK(is_only_nan());
                NAN_V_64
            }
            FloatTypeSubKind::Range => {
                if self.has_minus_zero() {
                    return rt::max(-0.0f64, self.range_max());
                }
                self.range_max()
            }
            FloatTypeSubKind::Set => {
                if self.has_minus_zero() {
                    return rt::max(-0.0f64, self.set_element(self.set_size().wrapping_sub(1)));
                }
                self.set_element(self.set_size().wrapping_sub(1))
            }
        }
    }

    #[inline]
    pub unsafe fn minmax(&self) -> pair<f64, f64> { pair::with_u1(self.min(), self.max()) }

    #[inline]
    pub unsafe fn is_constant_with_value(&self, value: f64) -> bool {
        if isnan_f64(value) {
            return self.is_only_nan();
        }
        if is_minus_zero(value) {
            return self.is_only_minus_zero();
        }
        let c = self.try_get_constant::<f64>();
        if c.to_bool() {
            return *c.deref_mut() == value;
        }
        false
    }

    #[inline]
    pub unsafe fn identify_minus_zero(value: Ptr<f64>) -> u32 {
        if is_minus_zero_f64(*value) {
            *value.m() = 0.0;
            return FloatTypeSpecial::MinusZero as u32;
        }
        FloatTypeSpecial::NoSpecialValues as u32
    }

    pub const KIND: TypeKind = TypeKind::Float64;

    #[inline]
    pub unsafe fn sub_kind(&self) -> FloatTypeSubKind { FloatTypeSubKind::from_raw_64(*self.base.sub_kind()) }

    pub unsafe fn contains(&self, value: f64) -> bool {
        if is_minus_zero(value) {
            return self.has_minus_zero();
        }
        if isnan_f64(value) {
            return self.has_nan();
        }
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => false,
            FloatTypeSubKind::Range => self.range_min() <= value && value <= self.range_max(),
            FloatTypeSubKind::Set => {
                for i in 0..self.set_size() {
                    if self.set_element(i) == value {
                        return true;
                    }
                }
                false
            }
        }
    }

    pub unsafe fn equals(&self, other: Ptr<Self>) -> bool {
        if self.sub_kind() != other.sub_kind() {
            return false;
        }
        if self.special_values() != other.special_values() {
            return false;
        }
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => true,
            FloatTypeSubKind::Range => eq_f64(self.range::<f64>(), other.range::<f64>()),
            FloatTypeSubKind::Set => {
                if self.set_size() != other.set_size() {
                    return false;
                }
                for i in 0..self.set_size() {
                    if self.set_element(i) != other.set_element(i) {
                        return false;
                    }
                }
                true
            }
        }
    }

    pub unsafe fn is_subtype_of(&self, other: Ptr<Self>) -> bool {
        if (self.special_values() & !other.special_values()) != 0 {
            return false;
        }
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => true,
            FloatTypeSubKind::Range => {
                if !other.is_range() {
                    // This relies on the fact that we don't have singleton ranges.
                    // DCHECK_NE(range_min(), range_max());
                    return false;
                }
                other.range_min() <= self.range_min() && self.range_max() <= other.range_max()
            }
            FloatTypeSubKind::Set => match other.sub_kind() {
                FloatTypeSubKind::OnlySpecialValues => false,
                FloatTypeSubKind::Range => other.range_min() <= self.min() && self.max() <= other.range_max(),
                FloatTypeSubKind::Set => {
                    let mut i: i32 = 0;
                    while i < self.set_size() {
                        if !other.contains(self.set_element(i)) {
                            return false;
                        }
                        i += 1;
                    }
                    true
                }
            },
        }
    }

    pub unsafe fn least_upper_bound(lhs: Ptr<Self>, rhs: Ptr<Self>, zone: Ptr<Zone>) -> Self {
        let special_values = lhs.special_values() | rhs.special_values();
        if lhs.is_any() || rhs.is_any() {
            return Self::any(special_values);
        }
        let lhs_finite = lhs.is_set() || lhs.is_only_special_values();
        let rhs_finite = rhs.is_set() || rhs.is_only_special_values();
        if lhs_finite && rhs_finite {
            rt::object!(SmallVector<f64, 16>, result_elements = <SmallVector<f64, 16>>::construct());
            if lhs.is_set() {
                vector_append(result_elements, lhs.set_elements::<f64>());
            }
            if rhs.is_set() {
                vector_append(result_elements, rhs.set_elements::<f64>());
            }
            if result_elements.empty() {
                return Self::only_special_values::<{ Self::KIND as u8 }>(special_values);
            }
            sort::<_, Ptr<f64>>(result_elements);
            let it = unique(result_elements.begin_mut(), result_elements.end_mut());
            result_elements.pop_back(distance(it, result_elements.end_mut()) as usize);
            if result_elements.size() <= FLOAT_TYPE_MAX_SET_SIZE as usize {
                return Self::set_small_vector(result_elements, special_values, zone);
            }
            return Self::range_with_min_u32(
                *result_elements.front(),
                *result_elements.back_mut(),
                special_values,
                zone,
            );
        } else if lhs.is_only_special_values() {
            return *Self::replaced_special_values(rhs, special_values).as_float_64();
        } else if rhs.is_only_special_values() {
            return *Self::replaced_special_values(lhs, special_values).as_float_64();
        }
        // We need to construct a range.
        let result_min: f64 = rt::min(lhs.range_or_set_min::<f64>(), rhs.range_or_set_min::<f64>());
        let result_max: f64 = rt::max(lhs.range_or_set_max::<f64>(), rhs.range_or_set_max::<f64>());
        Self::range_with_min_u32(result_min, result_max, special_values, zone)
    }

    pub unsafe fn intersect(lhs: Ptr<Self>, rhs: Ptr<Self>, zone: Ptr<Zone>) -> Type {
        let special_values = lhs.special_values() & rhs.special_values();
        if lhs.is_any() {
            return Self::replaced_special_values(rhs, special_values);
        }
        if rhs.is_any() {
            return Self::replaced_special_values(lhs, special_values);
        }
        if lhs.is_only_special_values() || rhs.is_only_special_values() {
            return if special_values != 0 {
                Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
            } else {
                Type::none()
            };
        }
        if lhs.is_set() || rhs.is_set() {
            let x: Ptr<Self> = if lhs.is_set() { lhs } else { rhs };
            let y: Ptr<Self> = if lhs.is_set() { rhs } else { lhs };
            rt::object!(SmallVector<f64, 16>, result_elements = <SmallVector<f64, 16>>::construct());
            let mut i: i32 = 0;
            while i < x.set_size() {
                let element = x.set_element(i);
                if y.contains(element) {
                    result_elements.push_back(element);
                }
                i += 1;
            }
            if result_elements.empty() {
                return if special_values != 0 {
                    Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
                } else {
                    Type::none()
                };
            }
            return Self::set_small_vector(result_elements, special_values, zone).base;
        }
        // DCHECK(lhs.is_range() && rhs.is_range());
        let result_min: f64 = rt::max(lhs.min(), rhs.min());
        let result_max: f64 = rt::min(lhs.max(), rhs.max());
        if result_min < result_max {
            return Self::range_with_min_u32(result_min, result_max, special_values, zone).base;
        } else if result_min == result_max {
            return Self::set_initializer_list(initializer_list::of(&[result_min]), special_values, zone).base;
        }
        if special_values != 0 {
            Self::only_special_values::<{ Self::KIND as u8 }>(special_values).base
        } else {
            Type::none()
        }
    }

    pub unsafe fn print_to(&self, stream: Ptr<ostream>) {
        let print_specials = PrintToClosure::<64> { this_: self.p() };
        print_str(stream, c"Float64".p());
        match self.sub_kind() {
            FloatTypeSubKind::OnlySpecialValues => {
                print_specials.call(stream);
            }
            FloatTypeSubKind::Range => {
                print_str(
                    print_str(print_str(stream, c"[".p()).shl_f64(self.range_min()), c", ".p())
                        .shl_f64(self.range_max()),
                    c"]".p(),
                );
                if self.has_special_values() {
                    print_str(stream, c"|".p());
                    print_specials.call(stream);
                }
            }
            FloatTypeSubKind::Set => {
                print_str(stream, c"{".p());
                let mut i: i32 = 0;
                while i < self.set_size() {
                    if i != 0 {
                        print_str(stream, c", ".p());
                    }
                    stream.shl_f64(self.set_element(i));
                    i += 1;
                }
                if self.has_special_values() {
                    print_str(stream, c"}|".p());
                    print_specials.call(stream);
                } else {
                    print_str(stream, c"}".p());
                }
            }
        }
    }

    pub unsafe fn allocate_on_heap(&self, factory: Ptr<Factory>) -> Handle_2<TurboshaftType> {
        let padding: u32 = 0;
        let min: f64;
        let max: f64;
        if self.is_only_special_values() {
            min = f64::INFINITY;
            max = -f64::INFINITY;
            Handle_2::<TurboshaftType>::from_handle(factory.new_turboshaft_float64_range_type(
                self.special_values(),
                padding,
                min,
                max,
                AllocationType::Young,
            ))
        } else if self.is_range() {
            pair { first: min, second: max } = self.minmax();
            Handle_2::<TurboshaftType>::from_handle(factory.new_turboshaft_float64_range_type(
                self.special_values(),
                padding,
                min,
                max,
                AllocationType::Young,
            ))
        } else {
            // DCHECK(is_set());
            let result = factory.new_turboshaft_float64_set_type(
                self.special_values(),
                self.set_size() as u32,
                AllocationType::Young,
            );
            let mut i: i32 = 0;
            while i < self.set_size() {
                result.set_elements(i, self.set_element(i));
                i += 1;
            }
            Handle_2::<TurboshaftType>::from_handle(result)
        }
    }

    #[inline]
    pub unsafe fn new<Payload: Copy>(
        sub_kind: FloatTypeSubKind,
        set_size: u8,
        special_values: u32,
        payload: Ptr<Payload>,
    ) -> Self {
        // DCHECK_EQ(special_values & ~(Special::kNaN | Special::kMinusZero), 0);
        Self { base: Type::new(Float64Type::KIND, sub_kind as u8, set_size, special_values, 0, payload) }
    }
}

rt::forward!(Float32Type as Any: any(special_values: u32) -> Self = Self::any);
rt::forward!(Float64Type as Any: any(special_values: u32) -> Self = Self::any);
rt::forward!(Float32Type as turboshaft_typer_unittest::Range<f32>: range(min: f32, max: f32, special_values: u32, zone: Ptr<Zone>) -> Self = Self::range_with_min_u32);
rt::forward!(Float64Type as turboshaft_typer_unittest::Range<f64>: range(min: f64, max: f64, special_values: u32, zone: Ptr<Zone>) -> Self = Self::range_with_min_u32);

pub trait SetF32<T>: Sized {
    unsafe fn set(elements: Vector<T>, special_values: u32, zone: Ptr<Zone>) -> Self;
}

rt::forward!(Float32Type as turboshaft_typer_unittest::Set<f32>: set(elements: initializer_list<f32>, special_values: u32, zone: Ptr<Zone>) -> Self = Self::set_initializer_list);
rt::forward!(Float64Type as turboshaft_typer_unittest::Set<f64>: set(elements: initializer_list<f64>, special_values: u32, zone: Ptr<Zone>) -> Self = Self::set_initializer_list);

impl<T: Copy, const BITS: usize> type_parser::Set<T> for FloatType<BITS>
where
    Self: SetF32<T>,
{
    #[inline(always)]
    unsafe fn set(elements: Ptr<vector<T, allocator<T>>>, zone: Ptr<Zone>) -> Self {
        FloatType::<BITS>::set::<T>(elements, zone)
    }
}

rt::forward!(Float32Type as SetF32<f32>: set(elements: Vector<f32>, special_values: u32, zone: Ptr<Zone>) -> Self = Self::set_vector);
rt::forward!(Float64Type as SetF32<f64>: set(elements: Vector<f64>, special_values: u32, zone: Ptr<Zone>) -> Self = Self::set_vector);
rt::forward!(Float32Type as ConstantF64<f32>: constant(constant: f32) -> Self = Self::constant);
rt::forward!(Float64Type as ConstantF64<f64>: constant(constant: f64) -> Self = Self::constant);

pub trait SubKind: Sized {
    unsafe fn sub_kind(&self) -> FloatTypeSubKind;
}

rt::forward!(Float32Type as RangeMin<f32>: range_min(&self) -> f32 = Self::range_min);
rt::forward!(Float64Type as RangeMin<f64>: range_min(&self) -> f64 = Self::range_min);
rt::forward!(Float32Type as RangeMax<f32>: range_max(&self) -> f32 = Self::range_max);
rt::forward!(Float64Type as RangeMax<f64>: range_max(&self) -> f64 = Self::range_max);

pub trait RangeMin<T>: Sized {
    unsafe fn range_min(&self) -> T;
}

pub trait RangeMax<T>: Sized {
    unsafe fn range_max(&self) -> T;
}

rt::forward!(Float32Type as SetElement<f32>: set_element(&self, index: i32) -> f32 = Self::set_element);
rt::forward!(Float64Type as SetElement<f64>: set_element(&self, index: i32) -> f64 = Self::set_element);

pub trait SetElement<T>: Sized {
    unsafe fn set_element(&self, index: i32) -> T;
}

rt::forward!(Float32Type as SubKind: sub_kind(&self) -> FloatTypeSubKind = Self::sub_kind);
rt::forward!(Float64Type as SubKind: sub_kind(&self) -> FloatTypeSubKind = Self::sub_kind);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleType {
    pub base: Type,
}

rt::derives!(TupleType, base: Type);

impl TupleType {
    /// Constructors
    #[inline]
    pub unsafe fn tuple_type(element0: Ptr<Type>, element1: Ptr<Type>, zone: Ptr<Zone>) -> Self {
        let mut p = rt::room!(PayloadOutlineSet<Type>);
        p.array = zone.allocate_array::<Type>(2);
        rt::dcheck!(!p.array.is_null());
        *p.array.add(0).m() = *element0;
        *p.array.add(1).m() = *element1;
        rt::local!(v = Self::construct(2, p.p()));
        *v
    }

    #[inline]
    pub unsafe fn tuple(elements: Vector<Type>, zone: Ptr<Zone>) -> Self {
        // DCHECK_LE(elements.size(), kMaxTupleSize);
        let mut p = rt::room!(PayloadOutlineSet<Type>);
        p.array = zone.allocate_array::<Type>(elements.size());
        rt::dcheck!(!p.array.is_null());
        for i in 0..elements.size() {
            *p.array.add(i).m() = *elements.index(i);
        }
        rt::local!(v = Self::construct(elements.size() as u8, p.p()));
        *v
    }

    /// Accessors
    #[inline]
    pub unsafe fn size(&self) -> i32 { *self.set_size() as i32 }

    #[inline]
    // DCHECK_LE(0, index);
    // DCHECK_LT(index, size());
    pub unsafe fn element(&self, index: i32) -> Ptr<Type> {
        self.get_payload::<PayloadOutlineSet<Type>>().array.offset(index as isize)
    }

    pub const KIND: TypeKind = TypeKind::Tuple;

    #[inline]
    pub unsafe fn construct(&self, tuple_size: u8, payload: Ptr<PayloadOutlineSet<Type>>) {
        Type::construct_with_kind_and_sub_kind::<PayloadOutlineSet<Type>>(
            self,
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
    // DCHECK(is_word32());
    pub unsafe fn as_word32(&self) -> Ptr<Word32Type> { self.p().cast() }

    #[inline]
    // DCHECK(is_word64());
    pub unsafe fn as_word64(&self) -> Ptr<Word64Type> { self.p().cast() }

    #[inline]
    // DCHECK(is_float32());
    pub unsafe fn as_float32(&self) -> Ptr<Float32Type> { self.p().cast() }

    #[inline]
    // DCHECK(is_float64());
    pub unsafe fn as_float64(&self) -> Ptr<Float64Type> { self.p().cast() }

    #[inline]
    // DCHECK(is_tuple());
    pub unsafe fn as_tuple(&self) -> Ptr<TupleType> { self.p().cast() }
}

#[inline]
pub unsafe fn print_type_kind(stream: Ptr<ostream>, kind: TypeKind) -> Ptr<ostream> {
    match kind {
        TypeKind::Invalid => print_str(stream, c"Invalid".p()),
        TypeKind::None => print_str(stream, c"None".p()),
        TypeKind::Word32 => print_str(stream, c"Word32".p()),
        TypeKind::Word64 => print_str(stream, c"Word64".p()),
        TypeKind::Float32 => print_str(stream, c"Float32".p()),
        TypeKind::Float64 => print_str(stream, c"Float64".p()),
        TypeKind::Tuple => print_str(stream, c"Tuple".p()),
        TypeKind::Any => print_str(stream, c"Any".p()),
    }
}

#[inline]
pub unsafe fn print_type(stream: Ptr<ostream>, type_: Ptr<Type>) -> Ptr<ostream> {
    type_.print_to(stream);
    stream
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<Type>>: op_shl(stream: Self, type_: Ptr<Type>) -> Self = print_type);

#[inline]
pub unsafe fn eq(lhs: Ptr<Type>, rhs: Ptr<Type>) -> bool { lhs.equals(rhs) }

rt::forward!(Ptr<Type> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashType {
    pub _empty: u8,
}

impl FastHashType {
    #[inline]
    pub unsafe fn call(self, v: Ptr<Type>) -> usize {
        // TODO(nicohartmann@): Fix fast_hash for outline payload once this is
        // required.
        unreachable!()
    }
}

pub unsafe fn uint64_to_high_low(value: usize) -> pair<u32, u32> { pair::with_u1((value >> 32) as u32, value as u32) }

impl Type {
    /// Comparison
    pub unsafe fn equals(&self, other: Ptr<Self>) -> bool {
        rt::dcheck!(!self.is_invalid());
        rt::dcheck!(!other.is_invalid());
        if *self.kind_value() != *other.kind_value() {
            return false;
        }
        match *self.kind_value() {
            TypeKind::Invalid => unreachable!(),
            TypeKind::None => true,
            TypeKind::Word32 => self.as_word32().equals(other.as_word32()),
            TypeKind::Word64 => self.as_word64().equals(other.as_word64()),
            TypeKind::Float32 => self.as_float32().equals(other.as_float32()),
            TypeKind::Float64 => self.as_float64().equals(other.as_float64()),
            TypeKind::Tuple => self.as_tuple().equals(other.as_tuple()),
            TypeKind::Any => true,
        }
    }

    pub unsafe fn is_subtype_of(&self, other: Ptr<Self>) -> bool {
        rt::dcheck!(!self.is_invalid());
        rt::dcheck!(!other.is_invalid());
        if other.is_any() || self.is_none() {
            return true;
        }
        if *self.kind_value() != *other.kind_value() {
            return false;
        }
        match *self.kind_value() {
            TypeKind::Invalid | TypeKind::None => unreachable!(),
            TypeKind::Word32 => self.as_word32().is_subtype_of(other.as_word32()),
            TypeKind::Word64 => self.as_word64().is_subtype_of(other.as_word64()),
            TypeKind::Float32 => self.as_float32().is_subtype_of(other.as_float32()),
            TypeKind::Float64 => self.as_float64().is_subtype_of(other.as_float64()),
            TypeKind::Tuple => self.as_tuple().is_subtype_of(other.as_tuple()),
            TypeKind::Any => unreachable!(),
        }
    }

    /// Printing
    pub unsafe fn print_to(&self, stream: Ptr<ostream>) {
        match *self.kind_value() {
            TypeKind::Invalid => {
                unreachable!();
            }
            TypeKind::None => {
                print_str(stream, c"None".p());
            }
            TypeKind::Word32 => {
                self.as_word32().print_to(stream);
            }
            TypeKind::Word64 => {
                self.as_word64().print_to(stream);
            }
            TypeKind::Float32 => {
                self.as_float32().print_to(stream);
            }
            TypeKind::Float64 => {
                self.as_float64().print_to(stream);
            }
            TypeKind::Tuple => {
                self.as_tuple().print_to(stream);
            }
            TypeKind::Any => {
                print_str(stream, c"Any".p());
            }
        }
    }

    pub unsafe fn print(&self) {
        rt::object!(os = StdoutStream::construct());
        self.print_to(os.cast());
        print_i8(os.cast(), b'\n' as i8);
    }

    /// Other functions
    pub unsafe fn least_upper_bound(lhs: Ptr<Self>, rhs: Ptr<Self>, zone: Ptr<Zone>) -> Self {
        if lhs.is_any() || rhs.is_any() {
            return Self::any();
        }
        if lhs.is_none() {
            return *rhs;
        }
        if rhs.is_none() {
            return *lhs;
        }
        // TODO(nicohartmann@): We might use more precise types here but currently
        // there is not much benefit in that.
        if lhs.kind() != rhs.kind() {
            return Self::any();
        }
        match lhs.kind() {
            TypeKind::Invalid | TypeKind::None | TypeKind::Any => unreachable!(),
            TypeKind::Word32 => Word32Type::least_upper_bound(lhs.as_word32(), rhs.as_word32(), zone).base,
            TypeKind::Word64 => Word64Type::least_upper_bound(lhs.as_word64(), rhs.as_word64(), zone).base,
            TypeKind::Float32 => Float32Type::least_upper_bound(lhs.as_float32(), rhs.as_float32(), zone).base,
            TypeKind::Float64 => Float64Type::least_upper_bound(lhs.as_float64(), rhs.as_float64(), zone).base,
            TypeKind::Tuple => TupleType::least_upper_bound(lhs.as_tuple(), rhs.as_tuple(), zone),
        }
    }

    pub unsafe fn parse_from_string(str_: Ptr<string_view>, zone: Ptr<Zone>) -> optional_3<Self> {
        let parser = TypeParser::new(*str_, zone);
        parser.parse()
    }

    pub unsafe fn allocate_on_heap(&self, factory: Ptr<Factory>) -> Handle_2<TurboshaftType> {
        rt::dcheck!(!factory.is_null());
        match *self.kind_value() {
            TypeKind::Invalid => unreachable!(),
            TypeKind::None => unimplemented!(),
            TypeKind::Word32 => self.as_word32().allocate_on_heap(factory),
            TypeKind::Word64 => self.as_word64().allocate_on_heap(factory),
            TypeKind::Float32 => self.as_float32().allocate_on_heap(factory),
            TypeKind::Float64 => self.as_float64().allocate_on_heap(factory),
            TypeKind::Tuple => unimplemented!(),
            TypeKind::Any => unimplemented!(),
        }
    }
}

rt::forward!(Word32Type as IsSubtypeOf: is_subtype_of(&self, other: Ptr<Word32Type>) -> bool = Self::is_subtype_of);
rt::forward!(Word64Type as IsSubtypeOf: is_subtype_of(&self, other: Ptr<Word64Type>) -> bool = Self::is_subtype_of);

pub unsafe fn least_upper_bound_from_ranges_32(
    l_from: u32,
    l_to: u32,
    r_from: u32,
    r_to: u32,
    zone: Ptr<Zone>,
) -> Word32Type {
    let lhs_wrapping = l_to < l_from;
    let rhs_wrapping = r_to < r_from;
    // Case 1: Both ranges non-wrapping
    // lhs ---|XXX|--  --|XXX|---  -|XXXXXX|-  ---|XX|--- -|XX|------
    // rhs -|XXX|----  ----|XXX|-  ---|XX|---  -|XXXXXX|- ------|XX|-
    // ==> -|XXXXX|--  --|XXXXX|-  -|XXXXXX|-  -|XXXXXX|- -|XXXXXXX|-
    if !lhs_wrapping && !rhs_wrapping {
        return Word32Type::range_with_from(l_from.min(r_from), l_to.max(r_to), zone);
    }
    // Case 2: Both ranges wrapping
    // lhs XXX|----|XXX   X|---|XXXXXX   XXXXXX|---|X   XX|--|XXXXXX
    // rhs X|---|XXXXXX   XXX|----|XXX   XX|--|XXXXXX   XXXXXX|--|XX
    // ==> XXX|-|XXXXXX   XXX|-|XXXXXX   XXXXXXXXXXXX   XXXXXXXXXXXX
    if lhs_wrapping && rhs_wrapping {
        let from = l_from.min(r_from);
        let to = l_to.max(r_to);
        if to >= from {
            return Word32Type::any();
        }
        let result = Word32Type::range_with_from(from, to, zone);
        // DCHECK_IMPLIES(result.is_range(), result.is_wrapping());
        return result;
    }
    if rhs_wrapping {
        return least_upper_bound_from_ranges_32(r_from, r_to, l_from, l_to, zone);
    }
    // DCHECK(lhs_wrapping);
    // DCHECK(!rhs_wrapping);
    // Case 3 & 4: lhs is wrapping, rhs is not
    // lhs XXX|----|XXX   XXX|----|XXX   XXXXX|--|XXX   X|-------|XX
    // rhs -------|XX|-   -|XX|-------   ----|XXXXX|-   ---|XX|-----
    // ==> XXX|---|XXXX   XXXX|---|XXX   XXXXXXXXXXXX   XXXXXX|--|XX
    if r_from <= l_to {
        if r_to <= l_to {
            // y covered by x
            return Word32Type::range_with_from(l_from, l_to, zone);
        }
        if r_to >= l_from {
            // ex3
            return Word32Type::any();
        }
        let result = Word32Type::range_with_from(l_from, r_to, zone); // ex 1
        // DCHECK_IMPLIES(result.is_range(), result.is_wrapping());
        result
    } else if r_to >= l_from {
        if r_from >= l_from {
            // y covered by x
            return Word32Type::range_with_from(l_from, l_to, zone);
        }
        // DCHECK_GT(r_from, l_to);  // handled above
        let result = Word32Type::range_with_from(r_from, l_to, zone); // ex 2
        // DCHECK_IMPLIES(result.is_range(), result.is_wrapping());
        result
    } else {
        let df = r_from.wrapping_sub(l_to);
        let dt = l_from.wrapping_sub(r_to);
        // ex 4
        let result: Word32Type = if df > dt {
            Word32Type::range_with_from(r_from, l_to, zone)
        } else {
            Word32Type::range_with_from(l_from, r_to, zone)
        };
        // DCHECK_IMPLIES(result.is_range(), result.is_wrapping());
        result
    }
}

pub unsafe fn least_upper_bound_from_ranges_64(
    l_from: usize,
    l_to: usize,
    r_from: usize,
    r_to: usize,
    zone: Ptr<Zone>,
) -> Word64Type {
    let lhs_wrapping = l_to < l_from;
    let rhs_wrapping = r_to < r_from;
    // Case 1: Both ranges non-wrapping
    // lhs ---|XXX|--  --|XXX|---  -|XXXXXX|-  ---|XX|--- -|XX|------
    // rhs -|XXX|----  ----|XXX|-  ---|XX|---  -|XXXXXX|- ------|XX|-
    // ==> -|XXXXX|--  --|XXXXX|-  -|XXXXXX|-  -|XXXXXX|- -|XXXXXXX|-
    if !lhs_wrapping && !rhs_wrapping {
        return Word64Type::range_with_from(l_from.min(r_from), l_to.max(r_to), zone);
    }
    // Case 2: Both ranges wrapping
    // lhs XXX|----|XXX   X|---|XXXXXX   XXXXXX|---|X   XX|--|XXXXXX
    // rhs X|---|XXXXXX   XXX|----|XXX   XX|--|XXXXXX   XXXXXX|--|XX
    // ==> XXX|-|XXXXXX   XXX|-|XXXXXX   XXXXXXXXXXXX   XXXXXXXXXXXX
    if lhs_wrapping && rhs_wrapping {
        let from = l_from.min(r_from);
        let to = l_to.max(r_to);
        if to >= from {
            return Word64Type::any();
        }
        let result = Word64Type::range_with_from(from, to, zone);
        // DCHECK_IMPLIES(result.is_range(), result.is_wrapping());
        return result;
    }
    if rhs_wrapping {
        return least_upper_bound_from_ranges_64(r_from, r_to, l_from, l_to, zone);
    }
    // DCHECK(lhs_wrapping);
    // DCHECK(!rhs_wrapping);
    // Case 3 & 4: lhs is wrapping, rhs is not
    // lhs XXX|----|XXX   XXX|----|XXX   XXXXX|--|XXX   X|-------|XX
    // rhs -------|XX|-   -|XX|-------   ----|XXXXX|-   ---|XX|-----
    // ==> XXX|---|XXXX   XXXX|---|XXX   XXXXXXXXXXXX   XXXXXX|--|XX
    if r_from <= l_to {
        if r_to <= l_to {
            // y covered by x
            return Word64Type::range_with_from(l_from, l_to, zone);
        }
        if r_to >= l_from {
            // ex3
            return Word64Type::any();
        }
        let result = Word64Type::range_with_from(l_from, r_to, zone); // ex 1
        // DCHECK_IMPLIES(result.is_range(), result.is_wrapping());
        result
    } else if r_to >= l_from {
        if r_from >= l_from {
            // y covered by x
            return Word64Type::range_with_from(l_from, l_to, zone);
        }
        // DCHECK_GT(r_from, l_to);  // handled above
        let result = Word64Type::range_with_from(r_from, l_to, zone); // ex 2
        // DCHECK_IMPLIES(result.is_range(), result.is_wrapping());
        result
    } else {
        let df = r_from.wrapping_sub(l_to);
        let dt = l_from.wrapping_sub(r_to);
        // ex 4
        let result: Word64Type = if df > dt {
            Word64Type::range_with_from(r_from, l_to, zone)
        } else {
            Word64Type::range_with_from(l_from, r_to, zone)
        };
        // DCHECK_IMPLIES(result.is_range(), result.is_wrapping());
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintToClosure<const BITS: usize> {
    pub this_: Ptr<FloatType<BITS>>,
}

impl<const BITS: usize> PrintToClosure<BITS> {
    #[inline]
    pub unsafe fn call(&self, stream: Ptr<ostream>) {
        if self.this_.has_nan() {
            print_str(
                print_str(stream, c"NaN".p()),
                if self.this_.has_minus_zero() { c"|MinusZero".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
            );
        } else {
            // DCHECK(has_minus_zero());
            print_str(stream, c"MinusZero".p());
        }
    }
}

impl TupleType {
    /// Misc
    pub unsafe fn equals(&self, other: Ptr<Self>) -> bool {
        if self.size() != other.size() {
            return false;
        }
        let mut i: i32 = 0;
        while i < self.size() {
            if !self.element(i).equals(other.element(i)) {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn is_subtype_of(&self, other: Ptr<Self>) -> bool {
        if self.size() != other.size() {
            return false;
        }
        let mut i: i32 = 0;
        while i < self.size() {
            if !self.element(i).is_subtype_of(other.element(i)) {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn least_upper_bound(lhs: Ptr<Self>, rhs: Ptr<Self>, zone: Ptr<Zone>) -> Type {
        if lhs.size() != rhs.size() {
            return Type::any();
        }
        let mut p = rt::room!(PayloadOutlineSet<Type>);
        p.array = zone.allocate_array::<Type>(lhs.size() as usize);
        let mut i: i32 = 0;
        while i < lhs.size() {
            *p.array.offset(i as isize).m() = Type::least_upper_bound(lhs.element(i), rhs.element(i), zone);
            i += 1;
        }
        rt::local!(t = Self::construct(lhs.size() as u8, p.p()));
        t.base
    }

    pub unsafe fn print_to(&self, stream: Ptr<ostream>) {
        print_str(stream, c"(".p());
        let mut i: i32 = 0;
        while i < self.size() {
            if i != 0 {
                print_str(stream, c", ".p());
            }
            self.element(i).print_to(stream);
            i += 1;
        }
        print_str(stream, c")".p());
    }
}
