// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/field-index-inl.h, src/objects/field-index.h

use crate::src::base::bit_field::{
    BitField_Encoding_14_2_usize, BitField_bool_13_1_usize, BitField_i32_0_13_usize, BitField_i32_16_10_usize,
    BitField_i32_26_8_usize, base_kShift_185f4, base_kShift_21828, base_kShift_39a91, base_kShift_6949d,
    base_kShift_af837,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{kAcquireLoad, kTaggedSize};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{FieldStorageLocation, PropertyDetails, Representation};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::utils::utils::PrintF;

impl FieldIndex {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn ForInObjectOffset(offset: i32, encoding: FieldIndex_Encoding) -> Self {
        Self::new_bool(true, offset, encoding, 0, 0)
    }

    #[inline]
    pub unsafe fn ForPropertyIndex(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        mut property_index: i32,
        representation: Representation,
    ) -> Self {
        let inobject_property_count = Map::GetInObjectProperties(map.op_arrow());
        let is_inobject = property_index < inobject_property_count;
        let first_field_offset_in_storage: i32;
        let offset: i32;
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

    /// Returns the index format accepted by the LoadFieldByIndex instruction.
    /// (In-object: zero-based from (object start + JSObject::kHeaderSize),
    /// out-of-object: zero-based from OFFSET_OF_DATA_START(PropertyArray).)
    #[inline]
    pub unsafe fn GetLoadByFieldIndex(self) -> i32 {
        // For efficiency, the LoadByFieldIndex instruction takes an index that is
        // optimized for quick access. If the property is inline, the index is
        // positive. If it's out-of-line, the encoded index is -raw_index - 1 to
        // disambiguate the zero out-of-line index from the zero inobject case.
        // The index itself is shifted up by one bit, the lower-most bit
        // signifying if the field is a mutable double box (1) or not (0).
        let mut result = self.offset_in_words();
        if self.is_inobject() {
            result = result.wrapping_sub(JSObject::kHeaderSize / kTaggedSize);
        } else {
            result = result.wrapping_sub(PropertyArray::OffsetOfDataStart_PropertyArray() / kTaggedSize);
            result = result.wrapping_neg().wrapping_sub(1);
        }
        result = result << 1;
        if self.is_double() { result | 1 } else { result }
    }

    #[inline]
    pub unsafe fn ForDescriptor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        descriptor_index: InternalIndex,
    ) -> Self {
        let details = DescriptorArray::GetDetails(
            Map::instance_descriptors_AcquireLoadTag(map.op_arrow(), kAcquireLoad).op_arrow(),
            descriptor_index,
        );
        Self::ForDetails(map, details)
    }

    #[inline]
    pub unsafe fn ForDetails(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, details: PropertyDetails) -> Self {
        let is_inobject = details.is_in_object();
        let offset = (details.field_offset() as i32).wrapping_mul(kTaggedSize);
        let encoding = Self::FieldEncoding(details.representation());
        let inobject_property_count = Map::GetInObjectProperties(map.op_arrow());
        let first_field_offset_in_storage: i32 = if is_inobject {
            Map::GetInObjectPropertyOffset(map.op_arrow(), 0)
        } else {
            PropertyArray::OffsetOfDataStart_PropertyArray()
        };
        Self::new_bool(is_inobject, offset, encoding, inobject_property_count, first_field_offset_in_storage)
    }
}

/// Wrapper class to hold a field index, usually but not necessarily generated
/// from a property index. When available, the wrapper class captures additional
/// information to allow the field index to be translated back into the property
/// index it was originally generated from.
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
    pub unsafe fn is_inobject(self) -> bool {
        BitField_bool_13_1_usize::base_decode_usize_b947b::<{ BitField_bool_13_1_usize::base_kMask_b7b45 }>(
            self.bit_field_,
        )
    }

    #[inline]
    pub unsafe fn is_double(self) -> bool {
        BitField_Encoding_14_2_usize::base_decode_usize_aee8f::<
            { BitField_Encoding_14_2_usize::base_kMask_fcdac },
            { base_kShift_af837 },
        >(self.bit_field_)
            == Self::kDouble
    }

    /// Offset from beginning of the storage object. This is the JSObject for
    /// in-object properties (is_inobject == true) and the PropertyArray for
    /// out-of-object properties (is_inobject == false).
    #[inline]
    pub unsafe fn offset(self) -> i32 {
        BitField_i32_0_13_usize::base_decode_usize_0498b::<
            { BitField_i32_0_13_usize::base_kMask_22bf7 },
            { base_kShift_185f4 },
        >(self.bit_field_)
    }

    #[inline]
    pub unsafe fn bit_field(self) -> usize { self.bit_field_ }

    /// Zero-indexed from beginning of the storage object. Matches the
    /// field_offset() in the PropertyDetails.
    #[inline]
    pub unsafe fn offset_in_words(self) -> i32 { self.offset() / kTaggedSize }

    #[inline]
    pub unsafe fn outobject_array_index(self) -> i32 {
        (self.offset() / kTaggedSize).wrapping_sub(FieldStorageLocation::kFirstOutOfObjectOffsetInWords as i32)
    }

    /// Zero-based from the first in-object property. Overflows to out-of-object
    /// properties.
    #[inline]
    pub unsafe fn property_index(self) -> i32 {
        let mut index = self.offset().wrapping_sub(self.first_field_offset_in_storage()) / kTaggedSize;
        if !self.is_inobject() {
            index = index.wrapping_add(BitField_i32_16_10_usize::base_decode_usize_0498b::<
                { BitField_i32_16_10_usize::base_kMask_437e0 },
                { base_kShift_21828 },
            >(self.bit_field_));
        }
        index
    }

    #[inline]
    pub unsafe fn GetFieldAccessStubKey(self) -> i32 {
        (self.bit_field_
            & (BitField_bool_13_1_usize::base_kMask_b7b45
                | BitField_Encoding_14_2_usize::base_kMask_fcdac
                | BitField_i32_0_13_usize::base_kMask_22bf7)) as i32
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
            bit_field_: BitField_bool_13_1_usize::base_encode_bool_5b717::<{ base_kShift_6949d }>(is_inobject)
                | BitField_Encoding_14_2_usize::base_encode_T_98db5::<{ base_kShift_af837 }>(encoding)
                | BitField_i32_26_8_usize::base_encode_i32_439fb::<
                    { BitField_i32_26_8_usize::base_kMax_8048b },
                    { base_kShift_39a91 },
                >(first_field_offset_in_storage)
                | BitField_i32_0_13_usize::base_encode_i32_439fb::<
                    { BitField_i32_0_13_usize::base_kMax_a6407 },
                    { base_kShift_185f4 },
                >(offset)
                | BitField_i32_16_10_usize::base_encode_i32_439fb::<
                    { BitField_i32_16_10_usize::base_kMax_6bda3 },
                    { base_kShift_21828 },
                >(inobject_property_count),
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
    pub unsafe fn first_field_offset_in_storage(self) -> i32 {
        BitField_i32_26_8_usize::base_decode_usize_0498b::<
            { BitField_i32_26_8_usize::base_kMask_6dded },
            { base_kShift_39a91 },
        >(self.bit_field_)
    }
}
