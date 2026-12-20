// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-details-inl.h, src/objects/property-details.h

use crate::include::v8_object::{DontDelete, DontEnum, None_, ReadOnly};
use crate::src::base::bit_field::{
    BitField_Display_5_1, BitField_DisposableStackState_0_1, BitField_PropertyAttributes_2_3,
    BitField_PropertyCellType_5_3, BitField_bool_30_1, BitField_u16_19_11, BitField_u32_6_3, BitField_u32_8_23,
    BitField_u32_9_10, DisposeHintBit, base_kShift_185f4, base_kShift_1b599, base_kShift_20d63, base_kShift_2d3a5,
    base_kShift_41d33, base_kShift_55e82, base_kShift_aba77, base_kShift_e82a8, base_kShift_ef6c2,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{kBitsPerByte, kTaggedSize};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;

impl PropertyDetails {
    // Include the non-inl header before the rest of the headers.

    /// Conversion for storing details as Object.
    #[inline]
    pub unsafe fn new_Tagged_Smi(smi: Tagged_Smi) -> Self { Self { value_: smi.value() as u32 } }

    #[inline]
    pub unsafe fn AsSmi(self) -> Tagged_Smi {
        // Ensure the upper 2 bits have the same value by sign extending it. This is
        // necessary to be able to use the 31st bit of the property details.
        let value = (self.value_ << 1) as i32;
        Smi::FromInt(value >> 1)
    }

    #[inline]
    pub unsafe fn field_width_in_words(self) -> i32 { 1 }
}

/// ES6 6.1.7.1
pub type PropertyAttributes = u32;
pub const NONE: PropertyAttributes = None_;
pub const READ_ONLY: PropertyAttributes = ReadOnly;
pub const DONT_ENUM: PropertyAttributes = DontEnum;
pub const DONT_DELETE: PropertyAttributes = DontDelete;
pub const ALL_ATTRIBUTES_MASK: PropertyAttributes = READ_ONLY | DONT_ENUM | DONT_DELETE;
pub const SEALED: PropertyAttributes = DONT_DELETE;
pub const FROZEN: PropertyAttributes = SEALED | READ_ONLY;
/// Used in runtime to indicate a property is absent.
pub const ABSENT: PropertyAttributes = 64;

#[inline(always)]
pub unsafe fn PropertyAttributesFromInt(value: i32) -> PropertyAttributes { value as PropertyAttributes }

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

const _: () = assert!(ALL_PROPERTIES as i32 == crate::include::v8_object::ALL_PROPERTIES as i32);

const _: () = assert!(ONLY_WRITABLE as i32 == crate::include::v8_object::ONLY_WRITABLE as i32);

const _: () = assert!(ONLY_ENUMERABLE as i32 == crate::include::v8_object::ONLY_ENUMERABLE as i32);

const _: () = assert!(ONLY_CONFIGURABLE as i32 == crate::include::v8_object::ONLY_CONFIGURABLE as i32);

const _: () = assert!(SKIP_STRINGS as i32 == crate::include::v8_object::SKIP_STRINGS as i32);

const _: () = assert!(SKIP_SYMBOLS as i32 == crate::include::v8_object::SKIP_SYMBOLS as i32);

/// Order of kinds is significant.
/// Must fit in the BitField PropertyDetails::KindField.
pub type PropertyKind = i32;
pub mod property_kind {
    pub const kData: i32 = 0;
    pub const kAccessor: i32 = 1;
}

/// Order of modes is significant.
/// Must fit in the BitField PropertyDetails::LocationField.
pub type PropertyLocation = i32;
pub mod property_location {
    pub const kField: i32 = 0;
    pub const kDescriptor: i32 = 1;
}

/// Order of modes is significant.
/// Must fit in the BitField PropertyDetails::ConstnessField.
pub type PropertyConstness = i32;
pub mod property_constness {
    pub const kMutable: i32 = 0;
    pub const kConst: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Representation {
    pub kind_: i8,
}
// Make sure kind fits in int8.
const _: () = assert!(Representation::kNumRepresentations as i32 <= 1 << kBitsPerByte);

pub type Representation_Kind = u32;
impl Representation {
    pub const kNone: Representation_Kind = 0;
    pub const kSmi: Representation_Kind = 1;
    pub const kDouble: Representation_Kind = 2;
    pub const kHeapObject: Representation_Kind = 3;
    pub const kTagged: Representation_Kind = 4;
    /// This representation is used for WasmObject fields and basically means
    /// that the actual field type information must be taken from the Wasm RTT
    /// associated with the map.
    pub const kWasmValue: Representation_Kind = 5;
    pub const kNumRepresentations: Representation_Kind = 6;

    #[inline]
    pub unsafe fn new() -> Self { Self { kind_: Self::kNone as i8 } }

    #[inline]
    pub unsafe fn None_() -> Self { Self::new_Kind(Self::kNone) }

    #[inline]
    pub unsafe fn Tagged() -> Self { Self::new_Kind(Self::kTagged) }

    #[inline]
    pub unsafe fn Smi() -> Self { Self::new_Kind(Self::kSmi) }

    #[inline]
    pub unsafe fn Double() -> Self { Self::new_Kind(Self::kDouble) }

    #[inline]
    pub unsafe fn HeapObject() -> Self { Self::new_Kind(Self::kHeapObject) }

    #[inline]
    pub unsafe fn WasmValue() -> Self { Self::new_Kind(Self::kWasmValue) }

    #[inline]
    pub unsafe fn FromKind(kind: Representation_Kind) -> Self { Self::new_Kind(kind) }

    #[inline]
    pub unsafe fn Equals(self, other: Self) -> bool { self.kind_ == other.kind_ }

    /// Returns true if a change from this representation to a more general one
    /// might cause a map deprecation.
    #[inline]
    pub unsafe fn MightCauseMapDeprecation(self) -> bool {
        // HeapObject to tagged representation change can be done in-place.
        // Boxed double to tagged transition is always done in-place.
        // Note that WasmValue is not supposed to be changed at all (the only
        // representation it fits into is WasmValue), so for the sake of predicate
        // correctness we treat it as in-place "changeable".
        if self.IsTagged() || self.IsHeapObject() || self.IsDouble() || self.IsWasmValue() {
            return false;
        }
        // None to double and smi to double representation changes require
        // deprecation, because doubles might require box allocation, see
        // CanBeInPlaceChangedTo().
        true
    }

    #[inline]
    pub unsafe fn CanBeInPlaceChangedTo(self, other: Self) -> bool {
        if self.Equals(other) {
            return true;
        }
        if self.IsWasmValue() || other.IsWasmValue() {
            return false;
        }
        // If it's just a representation generalization case (i.e. property kind and
        // attributes stays unchanged) it's fine to transition from None to anything
        // but double without any modification to the object, because the default
        // uninitialized value for representation None can be overwritten by both
        // smi and tagged values. Doubles, however, would require a box allocation.
        if self.IsNone() {
            return !other.IsDouble();
        }
        if !other.IsTagged() {
            return false;
        }
        true
    }

    /// Return the most generic representation that this representation can be
    /// changed to in-place. If an in-place representation change is not allowed,
    /// then this will return the current representation.
    #[inline]
    pub unsafe fn MostGenericInPlaceChange(self) -> Self {
        if self.IsWasmValue() {
            return Self::WasmValue();
        }
        Self::Tagged()
    }

    #[inline]
    pub unsafe fn is_more_general_than(self, other: *const Self) -> bool {
        if self.IsWasmValue() {
            return false;
        }
        if self.IsHeapObject() {
            return (*other).IsNone();
        }
        self.kind_ > (*other).kind_
    }

    #[inline]
    pub unsafe fn fits_into(this: *const Self, other: Self) -> bool {
        other.is_more_general_than(this) || other.Equals(*this)
    }

    #[inline]
    pub unsafe fn generalize(this: *mut Self, other: Self) -> Self {
        if Self::fits_into(&raw const other, *this) {
            return *this;
        }
        if other.is_more_general_than(this) {
            return other;
        }
        Self::Tagged()
    }

    #[inline]
    pub unsafe fn kind(self) -> Representation_Kind { self.kind_ as Representation_Kind }

    #[inline]
    pub unsafe fn IsNone(self) -> bool { self.kind_ as i32 == Self::kNone as i32 }

    #[inline]
    pub unsafe fn IsWasmValue(self) -> bool { self.kind_ as i32 == Self::kWasmValue as i32 }

    #[inline]
    pub unsafe fn IsTagged(self) -> bool { self.kind_ as i32 == Self::kTagged as i32 }

    #[inline]
    pub unsafe fn IsSmi(self) -> bool { self.kind_ as i32 == Self::kSmi as i32 }

    #[inline]
    pub unsafe fn IsDouble(self) -> bool { self.kind_ as i32 == Self::kDouble as i32 }

    #[inline]
    pub unsafe fn IsHeapObject(self) -> bool { self.kind_ as i32 == Self::kHeapObject as i32 }

    #[inline]
    pub unsafe fn Mnemonic(self) -> *const i8 {
        match self.kind_ as Representation_Kind {
            Self::kNone => return c"v".as_ptr(),
            Self::kTagged => return c"t".as_ptr(),
            Self::kSmi => return c"s".as_ptr(),
            Self::kDouble => return c"d".as_ptr(),
            Self::kHeapObject => return c"h".as_ptr(),
            Self::kWasmValue => return c"w".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn new_Kind(k: Representation_Kind) -> Self { Self { kind_: k as i8 } }
}

pub const kDescriptorIndexBitCount: i32 = 10;

/// The maximum bits to describe the first offset of the first field in an
/// object. Limits the space available for the header and the embedder fields.
pub const kFirstInobjectPropertyOffsetBitCount: i32 = 8;

/// The maximum number of descriptors we want in a descriptor array.  It should
/// fit in a page and also the following should hold:
/// kMaxNumberOfDescriptors + kFieldsAdded <= PropertyArray::kMaxLength.
pub const kMaxNumberOfDescriptors: i32 = (1 << kDescriptorIndexBitCount) - 4;

pub const kInvalidEnumCacheSentinel: i32 = (1 << kDescriptorIndexBitCount) - 1;

/// A PropertyCell's property details contains a cell type that is meaningful if
/// the cell is still valid (does not hold the hole).
pub type PropertyCellType = i32;
pub mod property_cell_type {
    /// Cell will no longer be tracked as constant.
    pub const kMutable: i32 = 0;
    /// The PREMONOMORPHIC of property cells.
    pub const kUndefined: i32 = 1;
    /// Cell has been assigned only once.
    pub const kConstant: i32 = 2;
    /// Cell has been assigned only one type.
    pub const kConstantType: i32 = 3;
    /// Temporary value indicating an ongoing property cell state transition. Only
    /// observable by a background thread.
    pub const kInTransition: i32 = 4;
    /// Value for dictionaries not holding cells, must be 0:
    pub const kNoCell: i32 = kMutable;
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
    pub const kFirstOutOfObjectOffsetInWords: u16 = 2;

    #[inline]
    pub unsafe fn First(in_object_start_in_words: u8, instance_size_in_words: i32) -> Self {
        // If there is any room in the object, the first field is an in-object
        // field, otherwise it's out-of-object.
        if (in_object_start_in_words as i32) < instance_size_in_words {
            Self { offset_in_words: in_object_start_in_words as u16, is_in_object: true }
        } else {
            Self { offset_in_words: Self::kFirstOutOfObjectOffsetInWords, is_in_object: false }
        }
    }

    #[inline]
    pub unsafe fn Next(self, instance_size_in_words: i32, field_width_in_words: i32) -> Self {
        let next_offset_in_words = self.offset_in_words.wrapping_add(field_width_in_words as u16);
        if !self.is_in_object {
            return Self { offset_in_words: next_offset_in_words, is_in_object: false };
        }
        if next_offset_in_words as i32 == instance_size_in_words {
            // The next property would overflow the in-object fields so it has to
            // move out-of-object.
            return Self { offset_in_words: Self::kFirstOutOfObjectOffsetInWords, is_in_object: false };
        }
        Self { offset_in_words: next_offset_in_words, is_in_object: true }
    }
}

/// PropertyDetails captures type and attributes for a property.
/// They are used both in property dictionaries and instance descriptors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDetails {
    pub value_: u32,
}

impl PropertyDetails {
    /// Property details for global dictionary properties.
    #[inline]
    pub unsafe fn new_PropertyKind_PropertyAttributes_PropertyCellTyp(
        kind: PropertyKind,
        attributes: PropertyAttributes,
        cell_type: PropertyCellType,
        dictionary_index: i32,
    ) -> Self {
        Self {
            value_: BitField_DisposableStackState_0_1::base_encode_T_645d9::<{ base_kShift_185f4 }>(kind)
                | BitField_Display_5_1::base_encode_T_645d9::<{ base_kShift_aba77 }>(property_location::kField)
                | BitField_PropertyAttributes_2_3::base_encode_T_ab1f7::<{ base_kShift_e82a8 }>(attributes)
                | DisposeHintBit::base_encode_T_645d9::<{ base_kShift_41d33 }>(property_constness::kMutable)
                | BitField_u32_8_23::base_encode_u32_83011::<
                    { BitField_u32_8_23::base_kMax_feedb },
                    { base_kShift_20d63 },
                >(dictionary_index as u32)
                | BitField_PropertyCellType_5_3::base_encode_T_645d9::<{ base_kShift_aba77 }>(cell_type),
        }
    }

    /// Property details for dictionary mode properties/elements.
    #[inline]
    pub unsafe fn new_PropertyKind_PropertyAttributes_PropertyConstne(
        kind: PropertyKind,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        dictionary_index: i32,
    ) -> Self {
        Self {
            value_: BitField_DisposableStackState_0_1::base_encode_T_645d9::<{ base_kShift_185f4 }>(kind)
                | BitField_Display_5_1::base_encode_T_645d9::<{ base_kShift_aba77 }>(property_location::kField)
                | BitField_PropertyAttributes_2_3::base_encode_T_ab1f7::<{ base_kShift_e82a8 }>(attributes)
                | DisposeHintBit::base_encode_T_645d9::<{ base_kShift_41d33 }>(constness)
                | BitField_u32_8_23::base_encode_u32_83011::<
                    { BitField_u32_8_23::base_kMax_feedb },
                    { base_kShift_20d63 },
                >(dictionary_index as u32)
                | BitField_PropertyCellType_5_3::base_encode_T_645d9::<{ base_kShift_aba77 }>(
                    property_cell_type::kNoCell,
                ),
        }
    }

    /// Property details for fast mode properties.
    #[inline]
    pub unsafe fn internal_new_PropertyKind_PropertyAttributes_PropertyLocatio_a1a6b(
        kind: PropertyKind,
        attributes: PropertyAttributes,
        location: PropertyLocation,
        constness: PropertyConstness,
        representation: Representation,
        field_offset: i32,
        in_object: bool,
    ) -> Self {
        Self {
            value_: BitField_DisposableStackState_0_1::base_encode_T_645d9::<{ base_kShift_185f4 }>(kind)
                | BitField_PropertyAttributes_2_3::base_encode_T_ab1f7::<{ base_kShift_e82a8 }>(attributes)
                | BitField_Display_5_1::base_encode_T_645d9::<{ base_kShift_aba77 }>(location)
                | DisposeHintBit::base_encode_T_645d9::<{ base_kShift_41d33 }>(constness)
                | BitField_u32_6_3::base_encode_u32_83011::<{ BitField_u32_6_3::base_kMax_af863 }, { base_kShift_1b599 }>(
                    Self::EncodeRepresentation(representation) as u32,
                )
                | BitField_u16_19_11::base_encode_u16_e51be((field_offset / kTaggedSize) as u16)
                | BitField_bool_30_1::base_encode_bool_2f93b::<{ base_kShift_ef6c2 }>(in_object),
        }
    }

    /// Property details describing a fast mode property without specifying its
    /// actual index.
    #[inline]
    pub unsafe fn internal_new_PropertyKind_PropertyAttributes_PropertyLocatio_79c96(
        kind: PropertyKind,
        attributes: PropertyAttributes,
        location: PropertyLocation,
        constness: PropertyConstness,
        representation: Representation,
    ) -> Self {
        Self {
            value_: BitField_DisposableStackState_0_1::base_encode_T_645d9::<{ base_kShift_185f4 }>(kind)
                | BitField_PropertyAttributes_2_3::base_encode_T_ab1f7::<{ base_kShift_e82a8 }>(attributes)
                | BitField_Display_5_1::base_encode_T_645d9::<{ base_kShift_aba77 }>(location)
                | DisposeHintBit::base_encode_T_645d9::<{ base_kShift_41d33 }>(constness)
                | BitField_u32_6_3::base_encode_u32_83011::<{ BitField_u32_6_3::base_kMax_af863 }, { base_kShift_1b599 }>(
                    Self::EncodeRepresentation(representation) as u32,
                ),
        }
    }

    #[inline]
    pub unsafe fn Empty(cell_type: PropertyCellType) -> Self {
        Self::new_PropertyKind_PropertyAttributes_PropertyCellTyp(property_kind::kData, NONE, cell_type, 0)
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.value_ == other.value_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.value_ != other.value_ }

    #[inline]
    pub unsafe fn pointer(self) -> i32 {
        BitField_u32_9_10::base_decode_u32_f0a0f::<{ BitField_u32_9_10::base_kMask_a5a8c }, { base_kShift_2d3a5 }>(
            self.value_,
        ) as i32
    }

    #[inline]
    pub unsafe fn set_pointer(self, i: i32) -> Self { Self::new_i32_i32(self.value_ as i32, i) }

    #[inline]
    pub unsafe fn set_cell_type(self, type_: PropertyCellType) -> Self {
        let mut details = self;
        details.value_ = BitField_PropertyCellType_5_3::base_update_u32_T_5b0e5::<
            { BitField_PropertyCellType_5_3::base_kMask_e4e00 },
            { base_kShift_aba77 },
        >(details.value_, type_);
        details
    }

    #[inline]
    pub unsafe fn set_index(self, index: i32) -> Self {
        let mut details = self;
        details.value_ = BitField_u32_8_23::update_u32_u32::<
            { BitField_u32_8_23::base_kMask_250bf },
            { BitField_u32_8_23::base_kMax_feedb },
            { base_kShift_20d63 },
        >(details.value_, index as u32);
        details
    }

    #[inline]
    pub unsafe fn CanSetIndex(index: i32) -> bool {
        BitField_u32_8_23::base_is_valid_u32_68029::<{ BitField_u32_8_23::base_kMax_feedb }>(index as u32)
    }

    #[inline]
    pub unsafe fn CopyWithRepresentation(self, representation: Representation) -> Self {
        Self::new_i32_Representation(self.value_ as i32, representation)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn CopyWithConstness(self, constness: PropertyConstness) -> Self {
        Self::new_i32_PropertyConstness(self.value_ as i32, constness)
    }

    #[inline]
    pub unsafe fn CopyAddAttributes(self, mut new_attributes: PropertyAttributes) -> Self {
        new_attributes = self.attributes() | new_attributes;
        Self::new_i32_PropertyAttributes(self.value_ as i32, new_attributes)
    }

    #[inline]
    pub unsafe fn EncodeRepresentation(representation: Representation) -> u8 { representation.kind() as u8 }

    #[inline]
    pub unsafe fn DecodeRepresentation(bits: u32) -> Representation { Representation::FromKind(bits) }

    #[inline]
    pub unsafe fn kind(self) -> PropertyKind {
        BitField_DisposableStackState_0_1::base_decode_u32_94e85::<
            { BitField_DisposableStackState_0_1::base_kMask_b80cf },
            { base_kShift_185f4 },
        >(self.value_)
    }

    #[inline]
    pub unsafe fn location(self) -> PropertyLocation {
        BitField_Display_5_1::base_decode_u32_94e85::<{ BitField_Display_5_1::base_kMask_75b76 }, { base_kShift_aba77 }>(
            self.value_,
        )
    }

    #[inline]
    pub unsafe fn constness(self) -> PropertyConstness {
        DisposeHintBit::base_decode_u32_94e85::<{ DisposeHintBit::base_kMask_dbedb }, { base_kShift_41d33 }>(
            self.value_,
        )
    }

    #[inline]
    pub unsafe fn attributes(self) -> PropertyAttributes {
        BitField_PropertyAttributes_2_3::base_decode_u32_f0a0f::<
            { BitField_PropertyAttributes_2_3::base_kMask_b9724 },
            { base_kShift_e82a8 },
        >(self.value_)
    }

    #[inline]
    pub unsafe fn HasKindAndAttributes(this: *mut Self, kind: PropertyKind, attributes: PropertyAttributes) -> bool {
        ((*this).value_
            & (BitField_DisposableStackState_0_1::base_kMask_b80cf | BitField_PropertyAttributes_2_3::base_kMask_b9724))
            == (BitField_DisposableStackState_0_1::base_encode_T_645d9::<{ base_kShift_185f4 }>(kind)
                | BitField_PropertyAttributes_2_3::base_encode_T_ab1f7::<{ base_kShift_e82a8 }>(attributes))
    }

    #[inline]
    pub unsafe fn dictionary_index(self) -> i32 {
        BitField_u32_8_23::base_decode_u32_f0a0f::<{ BitField_u32_8_23::base_kMask_250bf }, { base_kShift_20d63 }>(
            self.value_,
        ) as i32
    }

    #[inline]
    pub unsafe fn representation(self) -> Representation {
        Self::DecodeRepresentation(BitField_u32_6_3::base_decode_u32_f0a0f::<
            { BitField_u32_6_3::base_kMask_9ccf6 },
            { base_kShift_1b599 },
        >(self.value_))
    }

    #[inline]
    pub unsafe fn field_offset(self) -> u16 {
        BitField_u16_19_11::base_decode_u32_0ffa9::<{ BitField_u16_19_11::base_kMask_0e0d5 }, { base_kShift_55e82 }>(
            self.value_,
        )
    }

    #[inline]
    pub unsafe fn IsValidIndex(index: i32) -> bool {
        BitField_u32_8_23::base_is_valid_u32_68029::<{ BitField_u32_8_23::base_kMax_feedb }>(index as u32)
    }

    #[inline]
    pub unsafe fn IsReadOnly(self) -> bool { (self.attributes() & READ_ONLY) != 0 }

    #[inline]
    pub unsafe fn IsConfigurable(self) -> bool { (self.attributes() & DONT_DELETE) == 0 }

    #[inline]
    pub unsafe fn IsDontEnum(self) -> bool { (self.attributes() & DONT_ENUM) != 0 }

    #[inline]
    pub unsafe fn IsEnumerable(self) -> bool { !self.IsDontEnum() }

    #[inline]
    pub unsafe fn cell_type(self) -> PropertyCellType {
        BitField_PropertyCellType_5_3::base_decode_u32_94e85::<
            { BitField_PropertyCellType_5_3::base_kMask_e4e00 },
            { base_kShift_aba77 },
        >(self.value_)
    }

    #[inline]
    pub unsafe fn is_in_object(self) -> bool {
        BitField_bool_30_1::base_decode_u32_37bc9::<{ BitField_bool_30_1::base_kMask_4f662 }>(self.value_)
    }

    #[inline]
    pub unsafe fn storage_location(self) -> FieldStorageLocation {
        FieldStorageLocation { offset_in_words: self.field_offset(), is_in_object: self.is_in_object() }
    }

    pub const kAttributesReadOnlyMask: i32 = (READ_ONLY as i32) << base_kShift_e82a8;

    pub const kAttributesDontDeleteMask: i32 = (DONT_DELETE as i32) << base_kShift_e82a8;

    pub const kAttributesDontEnumMask: i32 = (DONT_ENUM as i32) << base_kShift_e82a8;

    pub const kInitialIndex: i32 = 1;

    pub const kConstIfDictConstnessTracking: PropertyConstness = property_constness::kMutable;
}

pub type PropertyDetails_PrintMode = i32;
impl PropertyDetails {
    pub const kPrintAttributes: PropertyDetails_PrintMode = 1 << 0;
    pub const kPrintOffsetInWords: PropertyDetails_PrintMode = 1 << 1;
    pub const kPrintRepresentation: PropertyDetails_PrintMode = 1 << 2;
    pub const kPrintPointer: PropertyDetails_PrintMode = 1 << 3;
    pub const kForProperties: PropertyDetails_PrintMode = Self::kPrintOffsetInWords | Self::kPrintAttributes;
    pub const kForTransitions: PropertyDetails_PrintMode = Self::kPrintAttributes;
    pub const kPrintFull: PropertyDetails_PrintMode = -1;

    /// Encodes those property details for non-global dictionary properties
    /// with an enumeration index of 0 as a single byte.
    #[inline]
    pub unsafe fn ToByte(this: *mut Self) -> u8 {
        // We only care about the value of KindField, ConstnessField, and
        // AttributesField. We've statically asserted earlier that these fields fit
        // into a byte together.

        const { assert!(property_location::kField == 0) };
        const { assert!(property_cell_type::kNoCell == 0) };
        // Only to be used when the enum index isn't actually maintained
        // by the PropertyDetails:
        (*this).value_ as u8
    }

    /// Only to be used for bytes obtained by ToByte. In particular, only used for
    /// non-global dictionary properties.
    #[inline]
    pub unsafe fn FromByte(encoded_details: u8) -> Self {
        // The 0-extension to 32bit sets PropertyLocation to kField,
        // PropertyCellType to kNoCell, and enumeration index to 0, as intended.
        // Everything else is obtained from |encoded_details|.
        let details = Self::new(encoded_details as u32);
        details
    }

    #[inline]
    pub unsafe fn new_i32_i32(value: i32, pointer: i32) -> Self {
        Self {
            value_: BitField_u32_9_10::update_u32_u32::<
                { BitField_u32_9_10::base_kMask_a5a8c },
                { BitField_u32_9_10::base_kMax_b1160 },
                { base_kShift_2d3a5 },
            >(value as u32, pointer as u32),
        }
    }

    #[inline]
    pub unsafe fn new_i32_Representation(value: i32, representation: Representation) -> Self {
        Self {
            value_: BitField_u32_6_3::update_u32_u32::<
                { BitField_u32_6_3::base_kMask_9ccf6 },
                { BitField_u32_6_3::base_kMax_af863 },
                { base_kShift_1b599 },
            >(value as u32, Self::EncodeRepresentation(representation) as u32),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_i32_PropertyConstness(value: i32, constness: PropertyConstness) -> Self {
        Self {
            value_: DisposeHintBit::base_update_u32_T_5b0e5::<
                { DisposeHintBit::base_kMask_dbedb },
                { base_kShift_41d33 },
            >(value as u32, constness),
        }
    }

    #[inline]
    pub unsafe fn new_i32_PropertyAttributes(value: i32, attributes: PropertyAttributes) -> Self {
        Self {
            value_: BitField_PropertyAttributes_2_3::base_update_u32_T_9f03b::<
                { BitField_PropertyAttributes_2_3::base_kMask_b9724 },
                { base_kShift_e82a8 },
            >(value as u32, attributes),
        }
    }

    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }
}

/// kField location is more general than kDescriptor, kDescriptor generalizes
/// only to itself.
#[inline]
pub unsafe fn IsGeneralizableTo(a: PropertyLocation, b: PropertyLocation) -> bool {
    b == property_location::kField || a == property_location::kDescriptor
}

/// PropertyConstness::kMutable constness is more general than
/// VariableMode::kConst, VariableMode::kConst generalizes only to itself.
#[inline]
pub unsafe fn IsGeneralizableTo_PropertyConstness(a: PropertyConstness, b: PropertyConstness) -> bool {
    b == property_constness::kMutable || a == property_constness::kConst
}

#[inline]
pub unsafe fn GeneralizeConstness(a: PropertyConstness, b: PropertyConstness) -> PropertyConstness {
    if a == property_constness::kMutable { property_constness::kMutable } else { b }
}
