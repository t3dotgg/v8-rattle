// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-details-inl.h, src/objects/property-details.h

use crate::include::v8_object;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_8, BIT_FIELD_SHIFT_9,
    BitField,
};
use crate::src::base::flags::Eq;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{BITS_PER_BYTE, TAGGED_SIZE};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;

/// ES6 6.1.7.1
pub type PropertyAttributes = u32;
pub const NONE: PropertyAttributes = v8_object::NONE;
pub const READ_ONLY: PropertyAttributes = v8_object::READ_ONLY;
pub const DONT_ENUM: PropertyAttributes = v8_object::DONT_ENUM;
pub const DONT_DELETE: PropertyAttributes = v8_object::DONT_DELETE;
pub const ALL_ATTRIBUTES_MASK: PropertyAttributes = READ_ONLY | DONT_ENUM | DONT_DELETE;
pub const SEALED: PropertyAttributes = DONT_DELETE;
pub const FROZEN: PropertyAttributes = SEALED | READ_ONLY;
/// Used in runtime to indicate a property is absent.
pub const ABSENT: PropertyAttributes = 64;

#[inline(always)]
// DCHECK_EQ(value & ~PropertyAttributes::ALL_ATTRIBUTES_MASK, 0);
pub unsafe fn property_attributes_from_int(value: i32) -> PropertyAttributes { value as PropertyAttributes }

pub type PropertyFilter = u32;
pub const ALL_PROPERTIES: PropertyFilter = 0;
pub const ONLY_WRITABLE: PropertyFilter = 1;
pub const ONLY_ENUMERABLE: PropertyFilter = 2;
pub const ONLY_CONFIGURABLE: PropertyFilter = 4;
pub const SKIP_STRINGS: PropertyFilter = 8;
pub const SKIP_SYMBOLS: PropertyFilter = 16;
pub const PRIVATE_NAMES_ONLY: PropertyFilter = 32;
pub const ENUMERABLE_STRINGS: PropertyFilter = ONLY_ENUMERABLE | SKIP_SYMBOLS;

// Enable fast comparisons of PropertyAttributes against PropertyFilters.
const _: () = assert!(ALL_PROPERTIES as i32 == NONE as i32);

const _: () = assert!(ONLY_WRITABLE as i32 == READ_ONLY as i32);

const _: () = assert!(ONLY_ENUMERABLE as i32 == DONT_ENUM as i32);

const _: () = assert!(ONLY_CONFIGURABLE as i32 == DONT_DELETE as i32);

const _: () = assert!(((SKIP_STRINGS as i32 | SKIP_SYMBOLS as i32) & ALL_ATTRIBUTES_MASK as i32) == 0);

const _: () = assert!(ALL_PROPERTIES as i32 == v8_object::ALL_PROPERTIES as i32);

const _: () = assert!(ONLY_WRITABLE as i32 == v8_object::ONLY_WRITABLE as i32);

const _: () = assert!(ONLY_ENUMERABLE as i32 == v8_object::ONLY_ENUMERABLE as i32);

const _: () = assert!(ONLY_CONFIGURABLE as i32 == v8_object::ONLY_CONFIGURABLE as i32);

const _: () = assert!(SKIP_STRINGS as i32 == v8_object::SKIP_STRINGS as i32);

const _: () = assert!(SKIP_SYMBOLS as i32 == v8_object::SKIP_SYMBOLS as i32);

impl PropertyKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Data as i32 || number > Self::Accessor as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertyKind {
    Data = 0,
    Accessor = 1,
}

impl PropertyLocation {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Field as i32 || number > Self::Descriptor as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertyLocation {
    Field = 0,
    Descriptor = 1,
}

impl PropertyConstness {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Mutable as i32 || number > Self::Const as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertyConstness {
    Mutable = 0,
    Const = 1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Representation {
    pub kind: i8,
}
// Make sure kind fits in int8.
const _: () = assert!(RepresentationKind::NumRepresentations as i32 <= 1 << BITS_PER_BYTE);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RepresentationKind {
    None,
    Smi,
    Double,
    HeapObject,
    Tagged,
    /// This representation is used for WasmObject fields and basically means
    /// that the actual field type information must be taken from the Wasm RTT
    /// associated with the map.
    WasmValue,
    NumRepresentations,
}

impl RepresentationKind {
    // The one with this number, if there is one.
    #[inline(always)]
    pub const fn try_from_raw(number: u32) -> Option<Self> {
        if number > Self::NumRepresentations as u32 {
            return None;
        }
        Some(unsafe { std::mem::transmute(number) })
    }

    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NumRepresentations as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Representation {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind: RepresentationKind::None as i8 } }

    #[inline]
    pub unsafe fn none() -> Self { Self::with_kind(RepresentationKind::None) }

    #[inline]
    pub unsafe fn tagged() -> Self { Self::with_kind(RepresentationKind::Tagged) }

    #[inline]
    pub unsafe fn smi() -> Self { Self::with_kind(RepresentationKind::Smi) }

    #[inline]
    pub unsafe fn double() -> Self { Self::with_kind(RepresentationKind::Double) }

    #[inline]
    pub unsafe fn heap_object() -> Self { Self::with_kind(RepresentationKind::HeapObject) }

    #[inline]
    pub unsafe fn wasm_value() -> Self { Self::with_kind(RepresentationKind::WasmValue) }

    #[inline]
    pub unsafe fn from_kind(kind: RepresentationKind) -> Self { Self::with_kind(kind) }

    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.kind == other.kind }

    /// Returns true if a change from this representation to a more general one
    /// might cause a map deprecation.
    #[inline]
    pub unsafe fn might_cause_map_deprecation(self) -> bool {
        // HeapObject to tagged representation change can be done in-place.
        // Boxed double to tagged transition is always done in-place.
        // Note that WasmValue is not supposed to be changed at all (the only
        // representation it fits into is WasmValue), so for the sake of predicate
        // correctness we treat it as in-place "changeable".
        if self.is_tagged() || self.is_heap_object() || self.is_double() || self.is_wasm_value() {
            return false;
        }
        // None to double and smi to double representation changes require
        // deprecation, because doubles might require box allocation, see
        // can_be_in_place_changed_to().
        rt::dcheck!(self.is_none() || self.is_smi());
        true
    }

    #[inline]
    pub unsafe fn can_be_in_place_changed_to(self, other: Self) -> bool {
        if self.equals(other) {
            return true;
        }
        if self.is_wasm_value() || other.is_wasm_value() {
            return false;
        }
        // If it's just a representation generalization case (i.e. property kind and
        // attributes stays unchanged) it's fine to transition from None to anything
        // but double without any modification to the object, because the default
        // uninitialized value for representation None can be overwritten by both
        // smi and tagged values. Doubles, however, would require a box allocation.
        if self.is_none() {
            return !other.is_double();
        }
        if !other.is_tagged() {
            return false;
        }
        rt::dcheck!(self.is_smi() || self.is_double() || self.is_heap_object());
        true
    }

    /// Return the most generic representation that this representation can be
    /// changed to in-place. If an in-place representation change is not allowed,
    /// then this will return the current representation.
    #[inline]
    pub unsafe fn most_generic_in_place_change(self) -> Self {
        if self.is_wasm_value() {
            return Self::wasm_value();
        }
        Self::tagged()
    }

    #[inline]
    pub unsafe fn is_more_general_than(self, other: *const Self) -> bool {
        if self.is_wasm_value() {
            return false;
        }
        if self.is_heap_object() {
            return (*other).is_none();
        }
        self.kind > (*other).kind
    }

    #[inline]
    pub unsafe fn fits_into(this: *const Self, other: Self) -> bool {
        other.is_more_general_than(this) || other.equals(*this)
    }

    #[inline]
    pub unsafe fn generalize(this: *mut Self, other: Self) -> Self {
        if Self::fits_into(&raw const other, *this) {
            return *this;
        }
        if other.is_more_general_than(this) {
            return other;
        }
        Self::tagged()
    }

    #[inline]
    pub unsafe fn kind(self) -> RepresentationKind { RepresentationKind::from_raw(self.kind as u32) }

    #[inline]
    pub unsafe fn is_none(self) -> bool { self.kind as i32 == RepresentationKind::None as i32 }

    #[inline]
    pub unsafe fn is_wasm_value(self) -> bool { self.kind as i32 == RepresentationKind::WasmValue as i32 }

    #[inline]
    pub unsafe fn is_tagged(self) -> bool { self.kind as i32 == RepresentationKind::Tagged as i32 }

    #[inline]
    pub unsafe fn is_smi(self) -> bool { self.kind as i32 == RepresentationKind::Smi as i32 }

    #[inline]
    pub unsafe fn is_double(self) -> bool { self.kind as i32 == RepresentationKind::Double as i32 }

    #[inline]
    pub unsafe fn is_heap_object(self) -> bool { self.kind as i32 == RepresentationKind::HeapObject as i32 }

    #[inline]
    pub unsafe fn mnemonic(self) -> *const i8 {
        match RepresentationKind::try_from_raw(self.kind as u32) {
            Some(RepresentationKind::None) => return c"v".as_ptr(),
            Some(RepresentationKind::Tagged) => return c"t".as_ptr(),
            Some(RepresentationKind::Smi) => return c"s".as_ptr(),
            Some(RepresentationKind::Double) => return c"d".as_ptr(),
            Some(RepresentationKind::HeapObject) => return c"h".as_ptr(),
            Some(RepresentationKind::WasmValue) => return c"w".as_ptr(),
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn with_kind(k: RepresentationKind) -> Self { Self { kind: k as i8 } }
}

pub const DESCRIPTOR_INDEX_BIT_COUNT: i32 = 10;

/// The maximum bits to describe the first offset of the first field in an
/// object. Limits the space available for the header and the embedder fields.
pub const FIRST_INOBJECT_PROPERTY_OFFSET_BIT_COUNT: i32 = 8;

/// The maximum number of descriptors we want in a descriptor array.  It should
/// fit in a page and also the following should hold:
/// MAX_NUMBER_OF_DESCRIPTORS + FIELDS_ADDED <= PropertyArray::kMaxLength.
pub const MAX_NUMBER_OF_DESCRIPTORS: i32 = (1 << DESCRIPTOR_INDEX_BIT_COUNT) - 4;

pub const INVALID_ENUM_CACHE_SENTINEL: i32 = (1 << DESCRIPTOR_INDEX_BIT_COUNT) - 1;

/// A PropertyCell's property details contains a cell type that is meaningful if
/// the cell is still valid (does not hold the hole).
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertyCellType {
    /// Cell will no longer be tracked as constant.
    Mutable,
    /// The PREMONOMORPHIC of property cells.
    Undefined,
    /// Cell has been assigned only once.
    Constant,
    /// Cell has been assigned only one type.
    ConstantType,
    /// Temporary value indicating an ongoing property cell state transition. Only
    /// observable by a background thread.
    InTransition,
}

impl PropertyCellType {
    /// Value for dictionaries not holding cells, must be 0:
    pub const NO_CELL: Self = Self::Mutable;
}

impl PropertyCellType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Mutable as i32 || number > Self::InTransition as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldStorageLocation {
    /// Offset from the start of the field storage, whether it's the JSObject for
    /// in-object properties or the PropertyArray for out-of-object properties.
    pub offset_in_words: u16,
    pub is_in_object: bool,
}

impl FieldStorageLocation {
    /// We don't have OFFSET_OF_DATA_START(PropertyArray) here so hard-code
    /// the value 2 (map + length). This is asserted elsewhere.
    pub const FIRST_OUT_OF_OBJECT_OFFSET_IN_WORDS: u16 = 2;

    #[inline]
    pub unsafe fn first(in_object_start_in_words: u8, instance_size_in_words: i32) -> Self {
        // If there is any room in the object, the first field is an in-object
        // field, otherwise it's out-of-object.
        if (in_object_start_in_words as i32) < instance_size_in_words {
            Self { offset_in_words: in_object_start_in_words as u16, is_in_object: true }
        } else {
            Self { offset_in_words: Self::FIRST_OUT_OF_OBJECT_OFFSET_IN_WORDS, is_in_object: false }
        }
    }

    #[inline]
    pub unsafe fn next(self, instance_size_in_words: i32, field_width_in_words: i32) -> Self {
        let next_offset_in_words = self.offset_in_words.wrapping_add(field_width_in_words as u16);
        if !self.is_in_object {
            return Self { offset_in_words: next_offset_in_words, is_in_object: false };
        }
        if next_offset_in_words as i32 == instance_size_in_words {
            // The next property would overflow the in-object fields so it has to
            // move out-of-object.
            return Self { offset_in_words: Self::FIRST_OUT_OF_OBJECT_OFFSET_IN_WORDS, is_in_object: false };
        }
        Self { offset_in_words: next_offset_in_words, is_in_object: true }
    }
}

/// PropertyDetails captures type and attributes for a property.
/// They are used both in property dictionaries and instance descriptors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDetails {
    pub value: u32,
}

pub type PropertyDetailsPrintMode = i32;
impl PropertyDetails {
    pub const PRINT_ATTRIBUTES: PropertyDetailsPrintMode = 1 << 0;
    pub const PRINT_OFFSET_IN_WORDS: PropertyDetailsPrintMode = 1 << 1;
    pub const PRINT_REPRESENTATION: PropertyDetailsPrintMode = 1 << 2;
    pub const PRINT_POINTER: PropertyDetailsPrintMode = 1 << 3;
    pub const FOR_PROPERTIES: PropertyDetailsPrintMode = Self::PRINT_OFFSET_IN_WORDS | Self::PRINT_ATTRIBUTES;
    pub const FOR_TRANSITIONS: PropertyDetailsPrintMode = Self::PRINT_ATTRIBUTES;
    pub const PRINT_FULL: PropertyDetailsPrintMode = -1;

    /// Property details for global dictionary properties.
    #[inline]
    pub unsafe fn with_kind(
        kind: PropertyKind,
        attributes: PropertyAttributes,
        cell_type: PropertyCellType,
        dictionary_index: i32,
    ) -> Self {
        Self {
            value: <BitField<PropertyKind, 0, 1>>::encode(kind)
                | <BitField<PropertyLocation, 5, 1>>::encode(PropertyLocation::Field)
                | BitField::<PropertyAttributes, 2, 3, u32>::encode_property_attributes::<{ BIT_FIELD_SHIFT_2 }>(
                    attributes,
                )
                | <BitField<PropertyConstness, 1, 1>>::encode(PropertyConstness::Mutable)
                | BitField::<u32, 8, 23, u32>::encode::<{ BitField::<u32, 8, 23, u32>::MAX }, { BIT_FIELD_SHIFT_8 }>(
                    dictionary_index as u32,
                )
                | <BitField<PropertyCellType, 5, 3>>::encode(cell_type),
        }
    }

    /// Property details for dictionary mode properties/elements.
    #[inline]
    pub unsafe fn with_kind_and_constness(
        kind: PropertyKind,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        dictionary_index: i32,
    ) -> Self {
        Self {
            value: <BitField<PropertyKind, 0, 1>>::encode(kind)
                | <BitField<PropertyLocation, 5, 1>>::encode(PropertyLocation::Field)
                | BitField::<PropertyAttributes, 2, 3, u32>::encode_property_attributes::<{ BIT_FIELD_SHIFT_2 }>(
                    attributes,
                )
                | <BitField<PropertyConstness, 1, 1>>::encode(constness)
                | BitField::<u32, 8, 23, u32>::encode::<{ BitField::<u32, 8, 23, u32>::MAX }, { BIT_FIELD_SHIFT_8 }>(
                    dictionary_index as u32,
                )
                | <BitField<PropertyCellType, 5, 3>>::encode(PropertyCellType::NO_CELL),
        }
    }

    /// Property details for fast mode properties.
    #[inline]
    // DCHECK(is_aligned(field_offset, TAGGED_SIZE));
    pub unsafe fn with_kind_and_location_and_field_offset(
        kind: PropertyKind,
        attributes: PropertyAttributes,
        location: PropertyLocation,
        constness: PropertyConstness,
        representation: Representation,
        field_offset: i32,
        in_object: bool,
    ) -> Self {
        Self {
            value: <BitField<PropertyKind, 0, 1>>::encode(kind)
                | BitField::<PropertyAttributes, 2, 3, u32>::encode_property_attributes::<{ BIT_FIELD_SHIFT_2 }>(
                    attributes,
                )
                | <BitField<PropertyLocation, 5, 1>>::encode(location)
                | <BitField<PropertyConstness, 1, 1>>::encode(constness)
                | BitField::<u32, 6, 3, u32>::encode::<{ BitField::<u32, 6, 3, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(
                    Self::encode_representation(representation) as u32,
                )
                | <BitField<u16, 19, 11>>::encode_u16((field_offset / TAGGED_SIZE) as u16)
                | <BitField<bool, 30, 1>>::encode::<{ BIT_FIELD_SHIFT_30 }>(in_object),
        }
    }

    /// Property details describing a fast mode property without specifying its
    /// actual index.
    #[inline]
    pub unsafe fn with_kind_and_location(
        kind: PropertyKind,
        attributes: PropertyAttributes,
        location: PropertyLocation,
        constness: PropertyConstness,
        representation: Representation,
    ) -> Self {
        Self {
            value: <BitField<PropertyKind, 0, 1>>::encode(kind)
                | BitField::<PropertyAttributes, 2, 3, u32>::encode_property_attributes::<{ BIT_FIELD_SHIFT_2 }>(
                    attributes,
                )
                | <BitField<PropertyLocation, 5, 1>>::encode(location)
                | <BitField<PropertyConstness, 1, 1>>::encode(constness)
                | BitField::<u32, 6, 3, u32>::encode::<{ BitField::<u32, 6, 3, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(
                    Self::encode_representation(representation) as u32,
                ),
        }
    }

    #[inline]
    pub unsafe fn empty(cell_type: PropertyCellType) -> Self { Self::with_kind(PropertyKind::Data, NONE, cell_type, 0) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.value == other.value }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.value != other.value }

    #[inline]
    pub unsafe fn pointer(self) -> i32 {
        BitField::<u32, 9, 10, u32>::decode::<{ BitField::<u32, 9, 10, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_9 }>(
            self.value,
        ) as i32
    }

    #[inline]
    pub unsafe fn set_pointer(self, i: i32) -> Self { Self::new_i32(self.value as i32, i) }

    #[inline]
    pub unsafe fn set_cell_type(self, type_: PropertyCellType) -> Self {
        let mut details = self;
        details.value = <BitField<PropertyCellType, 5, 3>>::update::<
            { <BitField<PropertyCellType, 5, 3>>::MASK_PROPERTY_CELL_TYPE },
            0,
            0,
        >(details.value, type_);
        details
    }

    #[inline]
    pub unsafe fn set_index(self, index: i32) -> Self {
        let mut details = self;
        details.value = BitField::<u32, 8, 23, u32>::update_u32::<
            { BitField::<u32, 8, 23, u32>::MASK_U32 },
            { BitField::<u32, 8, 23, u32>::MAX },
            { BIT_FIELD_SHIFT_8 },
        >(details.value, index as u32);
        details
    }

    #[inline]
    pub unsafe fn can_set_index(index: i32) -> bool {
        BitField::<u32, 8, 23, u32>::is_valid::<{ BitField::<u32, 8, 23, u32>::MAX }>(index as u32)
    }

    #[inline]
    pub unsafe fn copy_with_representation(self, representation: Representation) -> Self {
        Self::new_i32_with_representation(self.value as i32, representation)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn copy_with_constness(self, constness: PropertyConstness) -> Self {
        Self::new_i32_with_constness(self.value as i32, constness)
    }

    #[inline]
    pub unsafe fn copy_add_attributes(self, mut new_attributes: PropertyAttributes) -> Self {
        new_attributes = self.attributes() | new_attributes;
        Self::new_i32_with_attributes(self.value as i32, new_attributes)
    }

    #[inline]
    pub unsafe fn encode_representation(representation: Representation) -> u8 { representation.kind() as u8 }

    #[inline]
    pub unsafe fn decode_representation(bits: u32) -> Representation {
        Representation::from_kind(RepresentationKind::from_raw(bits))
    }

    #[inline]
    pub unsafe fn kind(self) -> PropertyKind { <BitField<PropertyKind, 0, 1>>::decode(self.value) }

    #[inline]
    pub unsafe fn location(self) -> PropertyLocation { <BitField<PropertyLocation, 5, 1>>::decode(self.value) }

    #[inline]
    pub unsafe fn constness(self) -> PropertyConstness { <BitField<PropertyConstness, 1, 1>>::decode(self.value) }

    #[inline]
    pub unsafe fn attributes(self) -> PropertyAttributes {
        BitField::<PropertyAttributes, 2, 3, u32>::decode::<
            { BitField::<PropertyAttributes, 2, 3, u32>::MASK_PROPERTY_ATTRIBUTES },
            { BIT_FIELD_SHIFT_2 },
        >(self.value)
    }

    #[inline]
    pub unsafe fn has_kind_and_attributes(this: *mut Self, kind: PropertyKind, attributes: PropertyAttributes) -> bool {
        ((*this).value
            & (<BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND
                | BitField::<PropertyAttributes, 2, 3, u32>::MASK_PROPERTY_ATTRIBUTES))
            == (<BitField<PropertyKind, 0, 1>>::encode(kind)
                | BitField::<PropertyAttributes, 2, 3, u32>::encode_property_attributes::<{ BIT_FIELD_SHIFT_2 }>(
                    attributes,
                ))
    }

    #[inline]
    pub unsafe fn dictionary_index(self) -> i32 {
        BitField::<u32, 8, 23, u32>::decode::<{ BitField::<u32, 8, 23, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_8 }>(
            self.value,
        ) as i32
    }

    #[inline]
    pub unsafe fn representation(self) -> Representation {
        Self::decode_representation(BitField::<u32, 6, 3, u32>::decode::<
            { BitField::<u32, 6, 3, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_6 },
        >(self.value))
    }

    #[inline]
    pub unsafe fn field_offset(self) -> u16 {
        <BitField<u16, 19, 11>>::decode::<{ <BitField<u16, 19, 11>>::MASK_U16 }, { BIT_FIELD_SHIFT_19 }>(self.value)
    }

    #[inline]
    pub unsafe fn is_valid_index(index: i32) -> bool {
        BitField::<u32, 8, 23, u32>::is_valid::<{ BitField::<u32, 8, 23, u32>::MAX }>(index as u32)
    }

    #[inline]
    pub unsafe fn is_read_only(self) -> bool { (self.attributes() & READ_ONLY) != 0 }

    #[inline]
    pub unsafe fn is_configurable(self) -> bool { (self.attributes() & DONT_DELETE) == 0 }

    #[inline]
    pub unsafe fn is_dont_enum(self) -> bool { (self.attributes() & DONT_ENUM) != 0 }

    #[inline]
    pub unsafe fn is_enumerable(self) -> bool { !self.is_dont_enum() }

    #[inline]
    pub unsafe fn cell_type(self) -> PropertyCellType { <BitField<PropertyCellType, 5, 3>>::decode(self.value) }

    #[inline]
    pub unsafe fn is_in_object(self) -> bool {
        <BitField<bool, 30, 1>>::decode::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>(self.value)
    }

    #[inline]
    pub unsafe fn storage_location(self) -> FieldStorageLocation {
        FieldStorageLocation { offset_in_words: self.field_offset(), is_in_object: self.is_in_object() }
    }

    pub const ATTRIBUTES_READ_ONLY_MASK: i32 = (READ_ONLY as i32) << BIT_FIELD_SHIFT_2;

    pub const ATTRIBUTES_DONT_DELETE_MASK: i32 = (DONT_DELETE as i32) << BIT_FIELD_SHIFT_2;

    pub const ATTRIBUTES_DONT_ENUM_MASK: i32 = (DONT_ENUM as i32) << BIT_FIELD_SHIFT_2;

    pub const INITIAL_INDEX: i32 = 1;

    pub const CONST_IF_DICT_CONSTNESS_TRACKING: PropertyConstness = PropertyConstness::Mutable;

    /// Encodes those property details for non-global dictionary properties
    /// with an enumeration index of 0 as a single byte.
    #[inline]
    pub unsafe fn to_byte(this: *mut Self) -> u8 {
        // We only care about the value of KindField, ConstnessField, and
        // AttributesField. We've statically asserted earlier that these fields fit
        // into a byte together.

        rt::dcheck!(matches!((*this).location(), PropertyLocation::Field));
        const { assert!(PropertyLocation::Field as i32 == 0) };
        rt::dcheck!(matches!((*this).cell_type(), PropertyCellType::NO_CELL));
        const { assert!(PropertyCellType::NO_CELL as i32 == 0) };
        // Only to be used when the enum index isn't actually maintained
        // by the PropertyDetails:
        rt::dcheck!(0 == (*this).dictionary_index());
        (*this).value as u8
    }

    /// Only to be used for bytes obtained by to_byte. In particular, only used for
    /// non-global dictionary properties.
    #[inline]
    pub unsafe fn from_byte(encoded_details: u8) -> Self {
        // The 0-extension to 32bit sets PropertyLocation to kField,
        // PropertyCellType to NO_CELL, and enumeration index to 0, as intended.
        // Everything else is obtained from |encoded_details|.
        let details = Self::new(encoded_details as u32);
        rt::dcheck!(matches!(details.location(), PropertyLocation::Field));
        rt::dcheck!(matches!(details.cell_type(), PropertyCellType::NO_CELL));
        rt::dcheck!(0 == details.dictionary_index());
        details
    }

    #[inline]
    pub unsafe fn new_i32(value: i32, pointer: i32) -> Self {
        Self {
            value: BitField::<u32, 9, 10, u32>::update_u32::<
                { BitField::<u32, 9, 10, u32>::MASK_U32 },
                { BitField::<u32, 9, 10, u32>::MAX },
                { BIT_FIELD_SHIFT_9 },
            >(value as u32, pointer as u32),
        }
    }

    #[inline]
    pub unsafe fn new_i32_with_representation(value: i32, representation: Representation) -> Self {
        Self {
            value: BitField::<u32, 6, 3, u32>::update_u32::<
                { BitField::<u32, 6, 3, u32>::MASK_U32 },
                { BitField::<u32, 6, 3, u32>::MAX },
                { BIT_FIELD_SHIFT_6 },
            >(value as u32, Self::encode_representation(representation) as u32),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_i32_with_constness(value: i32, constness: PropertyConstness) -> Self {
        Self { value: <BitField<PropertyConstness, 1, 1>>::update_1(value as u32, constness) }
    }

    #[inline]
    pub unsafe fn new_i32_with_attributes(value: i32, attributes: PropertyAttributes) -> Self {
        Self {
            value: BitField::<PropertyAttributes, 2, 3, u32>::update_property_attributes::<
                { BitField::<PropertyAttributes, 2, 3, u32>::MASK_PROPERTY_ATTRIBUTES },
                { BIT_FIELD_SHIFT_2 },
            >(value as u32, attributes),
        }
    }

    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value } }
}

rt::forward!(PropertyDetails as Eq<PropertyDetails>: eq(this: Self, other: Self) -> bool = Self::eq);

/// kField location is more general than Descriptor, Descriptor generalizes
/// only to itself.
#[inline]
pub unsafe fn is_generalizable_to(a: PropertyLocation, b: PropertyLocation) -> bool {
    matches!(b, PropertyLocation::Field) || matches!(a, PropertyLocation::Descriptor)
}

/// PropertyConstness::kMutable constness is more general than
/// VariableMode::kConst, VariableMode::kConst generalizes only to itself.
#[inline]
pub unsafe fn is_generalizable_to_property_constness(a: PropertyConstness, b: PropertyConstness) -> bool {
    matches!(b, PropertyConstness::Mutable) || matches!(a, PropertyConstness::Const)
}

#[inline]
pub unsafe fn generalize_constness(a: PropertyConstness, b: PropertyConstness) -> PropertyConstness {
    if matches!(a, PropertyConstness::Mutable) { PropertyConstness::Mutable } else { b }
}

impl PropertyDetails {
    // Include the non-inl header before the rest of the headers.

    /// Conversion for storing details as Object.
    #[inline]
    pub unsafe fn from_smi(smi: TaggedSmi) -> Self { Self { value: smi.value() as u32 } }

    #[inline]
    pub unsafe fn as_smi(self) -> TaggedSmi {
        // Ensure the upper 2 bits have the same value by sign extending it. This is
        // necessary to be able to use the 31st bit of the property details.
        let value = (self.value << 1) as i32;
        Smi::from_int(value >> 1)
    }

    #[inline]
    // DCHECK_EQ(location(), PropertyLocation::kField);
    pub unsafe fn field_width_in_words(self) -> i32 { 1 }
}
