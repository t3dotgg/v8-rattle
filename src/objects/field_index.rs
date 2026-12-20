// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/field-index-inl.h, src/objects/field-index.h

use crate::src::base::bit_field::{
    BitField_Encoding_14_2_usize, BitField_bool_13_1_usize, BitField_i32_0_13_usize, BitField_i32_16_10_usize,
    BitField_i32_26_8_usize,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{kAcquireLoad, kTaggedSize};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{FieldStorageLocation, PropertyDetails, Representation};
use crate::src::objects::tagged::Tagged_Map;
use crate::src::utils::utils::PrintF;

impl FieldIndex {
    #[inline]
    pub unsafe fn ForInObjectOffset(offset: i32, encoding: FieldIndex_Encoding) -> Self {
        Self::new_bool(true, offset, encoding, 0, 0)
    }

    #[inline]
    pub unsafe fn ForPropertyIndex(map: Tagged_Map, mut property_index: i32, representation: Representation) -> Self {
        let inobject_property_count = Map::GetInObjectProperties(map.op_arrow());
        let is_inobject: bool = property_index < inobject_property_count;
        let mut first_field_offset_in_storage: i32 = 0;
        let mut offset: i32 = 0;
        if is_inobject {
            first_field_offset_in_storage = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
            offset = Map::GetInObjectPropertyOffset(map.op_arrow(), property_index);
        } else {
            // Have to have these static asserts somewhere, why not here.
            first_field_offset_in_storage = PropertyArray::OffsetOfDataStart_PropertyArray();
            property_index = property_index.wrapping_sub(inobject_property_count);
            offset = PropertyArray::OffsetOfElementAt(property_index);
        }
        let encoding = Self::FieldEncoding(representation);
        Self::new_bool(is_inobject, offset, encoding, inobject_property_count, first_field_offset_in_storage)
    }

    // Returns the index format accepted by the LoadFieldByIndex instruction.
    // (In-object: zero-based from (object start + JSObject::kHeaderSize),
    // out-of-object: zero-based from OFFSET_OF_DATA_START(PropertyArray).)
    #[inline]
    pub unsafe fn GetLoadByFieldIndex(self) -> i32 {
        // For efficiency, the LoadByFieldIndex instruction takes an index that is
        // optimized for quick access. If the property is inline, the index is
        // positive. If it's out-of-line, the encoded index is -raw_index - 1 to
        // disambiguate the zero out-of-line index from the zero inobject case.
        // The index itself is shifted up by one bit, the lower-most bit
        // signifying if the field is a mutable double box (1) or not (0).
        let mut result: i32 = self.offset_in_words();
        if self.is_inobject() {
            result = result.wrapping_sub(JSObject::kHeaderSize / kTaggedSize);
        } else {
            result = result.wrapping_sub(PropertyArray::OffsetOfDataStart_PropertyArray() / kTaggedSize);
            result = result.wrapping_neg().wrapping_sub(1);
        }
        result = ((result as u32) << 1) as i32;
        if self.is_double() { result | 1 } else { result }
    }

    #[inline]
    pub unsafe fn ForDescriptor(map: Tagged_Map, descriptor_index: InternalIndex) -> Self {
        let details = DescriptorArray::GetDetails(
            Map::instance_descriptors_AcquireLoadTag(map.op_arrow(), kAcquireLoad).op_arrow(),
            descriptor_index,
        );
        Self::ForDetails(map, details)
    }

    #[inline]
    pub unsafe fn ForDetails(map: Tagged_Map, details: PropertyDetails) -> Self {
        let is_inobject: bool = details.is_in_object();
        let offset: i32 = (details.field_offset() as i32).wrapping_mul(kTaggedSize);
        let encoding = Self::FieldEncoding(details.representation());
        let inobject_property_count = Map::GetInObjectProperties(map.op_arrow());
        let mut first_field_offset_in_storage: i32 = 0;
        if is_inobject {
            first_field_offset_in_storage = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        } else {
            first_field_offset_in_storage = PropertyArray::OffsetOfDataStart_PropertyArray();
        }
        Self::new_bool(is_inobject, offset, encoding, inobject_property_count, first_field_offset_in_storage)
    }
}

// Wrapper class to hold a field index, usually but not necessarily generated
// from a property index. When available, the wrapper class captures additional
// information to allow the field index to be translated back into the property
// index it was originally generated from.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldIndex {
    pub bit_field_: usize,
}

pub type FieldIndex_Encoding = u32;
impl FieldIndex {
    pub const kTagged: FieldIndex_Encoding = 0;
    pub const kDouble: FieldIndex_Encoding = 1;
    pub const kWord32: FieldIndex_Encoding = 2;

    #[inline]
    pub unsafe fn new() -> Self { Self { bit_field_: 0 } }

    #[inline]
    pub unsafe fn is_inobject(self) -> bool { BitField_bool_13_1_usize::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn is_double(self) -> bool {
        BitField_Encoding_14_2_usize::decode(self.bit_field_) as i32 == Self::kDouble as i32
    }

    // Offset from beginning of the storage object. This is the JSObject for
    // in-object properties (is_inobject == true) and the PropertyArray for
    // out-of-object properties (is_inobject == false).
    #[inline]
    pub unsafe fn offset(self) -> i32 { BitField_i32_0_13_usize::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn bit_field(self) -> usize { self.bit_field_ }

    // Zero-indexed from beginning of the storage object. Matches the
    // field_offset() in the PropertyDetails.
    #[inline]
    pub unsafe fn offset_in_words(self) -> i32 { self.offset() / kTaggedSize }

    #[inline]
    pub unsafe fn outobject_array_index(self) -> i32 {
        (self.offset() / kTaggedSize).wrapping_sub(FieldStorageLocation::kFirstOutOfObjectOffsetInWords as i32)
    }

    // Zero-based from the first in-object property. Overflows to out-of-object
    // properties.
    #[inline]
    pub unsafe fn property_index(self) -> i32 {
        let mut index: i32 = self.offset().wrapping_sub(self.first_field_offset_in_storage()) / kTaggedSize;
        if !self.is_inobject() {
            index = index.wrapping_add(BitField_i32_16_10_usize::decode(self.bit_field_));
        }
        index
    }

    #[inline]
    pub unsafe fn GetFieldAccessStubKey(self) -> i32 {
        (self.bit_field_
            & (BitField_bool_13_1_usize::kMask | BitField_Encoding_14_2_usize::kMask | BitField_i32_0_13_usize::kMask))
            as i32
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.bit_field_ == other.bit_field_ }

    #[inline]
    pub unsafe fn new_bool(
        is_inobject: bool,
        offset: i32,
        encoding: FieldIndex_Encoding,
        inobject_property_count: i32,
        first_field_offset_in_storage: i32,
    ) -> Self {
        Self {
            bit_field_: BitField_bool_13_1_usize::encode(is_inobject)
                | BitField_Encoding_14_2_usize::encode(encoding)
                | BitField_i32_26_8_usize::encode(first_field_offset_in_storage)
                | BitField_i32_0_13_usize::encode(offset)
                | BitField_i32_16_10_usize::encode(inobject_property_count),
        }
    }

    #[inline]
    pub unsafe fn FieldEncoding(representation: Representation) -> FieldIndex_Encoding {
        match representation.kind() {
            Representation::kNone | Representation::kSmi | Representation::kHeapObject | Representation::kTagged => {
                return Self::kTagged;
            }
            Representation::kDouble => return Self::kDouble,
            _ => {}
        }
        PrintF(c"%s\n".as_ptr(), rt::va!(representation.Mnemonic()));
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn first_field_offset_in_storage(self) -> i32 { BitField_i32_26_8_usize::decode(self.bit_field_) }
}
