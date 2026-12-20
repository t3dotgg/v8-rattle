// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/field-index-inl.h, src/objects/field-index.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_26, BitField};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{ACQUIRE_LOAD, TAGGED_SIZE};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{FieldStorageLocation, PropertyDetails, Representation, RepresentationKind};
use crate::src::objects::tagged::Tagged;
use crate::src::utils::utils::printf;

/// Wrapper class to hold a field index, usually but not necessarily generated
/// from a property index. When available, the wrapper class captures additional
/// information to allow the field index to be translated back into the property
/// index it was originally generated from.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldIndex {
    pub bit_field: usize,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldIndexEncoding {
    Tagged,
    Double,
    Word32,
}

impl FieldIndexEncoding {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Word32 as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl FieldIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { bit_field: 0 } }

    #[inline]
    pub unsafe fn is_inobject(self) -> bool {
        BitField::<bool, 13, 1, usize>::decode::<{ BitField::<bool, 13, 1, usize>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn is_double(self) -> bool {
        matches!(BitField::<FieldIndexEncoding, 14, 2, usize>::decode(self.bit_field), FieldIndexEncoding::Double)
    }

    /// Offset from beginning of the storage object. This is the JSObject for
    /// in-object properties (is_inobject == true) and the PropertyArray for
    /// out-of-object properties (is_inobject == false).
    #[inline]
    pub unsafe fn offset(self) -> i32 {
        BitField::<i32, 0, 13, usize>::decode::<{ BitField::<i32, 0, 13, usize>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn bit_field(self) -> usize { self.bit_field }

    /// Zero-indexed from beginning of the storage object. Matches the
    /// field_offset() in the PropertyDetails.
    #[inline]
    // DCHECK(is_aligned(offset(), TAGGED_SIZE));
    pub unsafe fn offset_in_words(self) -> i32 { self.offset() / TAGGED_SIZE }

    #[inline]
    // DCHECK(!is_inobject());
    // DCHECK_EQ(first_field_offset_in_storage(), FieldStorageLocation::FIRST_OUT_OF_OBJECT_OFFSET_IN_WORDS *
    //     TAGGED_SIZE);
    pub unsafe fn outobject_array_index(self) -> i32 {
        self.offset() / TAGGED_SIZE - FieldStorageLocation::FIRST_OUT_OF_OBJECT_OFFSET_IN_WORDS as i32
    }

    /// Zero-based from the first in-object property. Overflows to out-of-object
    /// properties.
    #[inline]
    pub unsafe fn property_index(self) -> i32 {
        let mut index = self.offset().wrapping_sub(self.first_field_offset_in_storage()) / TAGGED_SIZE;
        if !self.is_inobject() {
            index = index.wrapping_add(BitField::<i32, 16, 10, usize>::decode::<
                { BitField::<i32, 16, 10, usize>::MASK_I32 },
                { BIT_FIELD_SHIFT_16 },
            >(self.bit_field));
        }
        index
    }

    #[inline]
    pub unsafe fn get_field_access_stub_key(self) -> i32 {
        (self.bit_field
            & (BitField::<bool, 13, 1, usize>::MASK_BOOL
                | BitField::<FieldIndexEncoding, 14, 2, usize>::MASK_FIELD_INDEX_ENCODING
                | BitField::<i32, 0, 13, usize>::MASK_I32)) as i32
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.bit_field == other.bit_field }

    #[inline]
    // DCHECK(is_aligned(first_field_offset_in_storage, TAGGED_SIZE));
    pub unsafe fn with_is_inobject(
        is_inobject: bool,
        offset: i32,
        encoding: FieldIndexEncoding,
        inobject_property_count: i32,
        first_field_offset_in_storage: i32,
    ) -> Self {
        Self {
            bit_field: BitField::<bool, 13, 1, usize>::encode::<{ BIT_FIELD_SHIFT_13 }>(is_inobject)
                | BitField::<FieldIndexEncoding, 14, 2, usize>::encode(encoding)
                | BitField::<i32, 26, 8, usize>::encode::<{ BitField::<i32, 26, 8, usize>::MAX }, { BIT_FIELD_SHIFT_26 }>(
                    first_field_offset_in_storage,
                )
                | BitField::<i32, 0, 13, usize>::encode::<{ BitField::<i32, 0, 13, usize>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                    offset,
                )
                | BitField::<i32, 16, 10, usize>::encode::<
                    { BitField::<i32, 16, 10, usize>::MAX },
                    { BIT_FIELD_SHIFT_16 },
                >(inobject_property_count),
        }
    }

    #[inline]
    pub unsafe fn field_encoding(representation: Representation) -> FieldIndexEncoding {
        match representation.kind() {
            RepresentationKind::None
            | RepresentationKind::Smi
            | RepresentationKind::HeapObject
            | RepresentationKind::Tagged => return FieldIndexEncoding::Tagged,
            RepresentationKind::Double => return FieldIndexEncoding::Double,
            _ => {}
        }
        printf(c"%s\n".as_ptr(), rt::va!(representation.mnemonic()));
        unreachable!()
    }

    #[inline]
    pub unsafe fn first_field_offset_in_storage(self) -> i32 {
        BitField::<i32, 26, 8, usize>::decode::<{ BitField::<i32, 26, 8, usize>::MASK_I32 }, { BIT_FIELD_SHIFT_26 }>(
            self.bit_field,
        )
    }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    // DCHECK_IMPLIES(encoding == kWord32, is_aligned(offset, INT32_SIZE));
    // DCHECK_IMPLIES(encoding == kTagged, is_aligned(offset, TAGGED_SIZE));
    // DCHECK_IMPLIES(encoding == kDouble, is_aligned(offset, DOUBLE_SIZE));
    pub unsafe fn for_in_object_offset(offset: i32, encoding: FieldIndexEncoding) -> Self {
        Self::with_is_inobject(true, offset, encoding, 0, 0)
    }

    #[inline]
    pub unsafe fn for_property_index(
        map: Tagged<Map>,
        mut property_index: i32,
        representation: Representation,
    ) -> Self {
        // DCHECK(map->instance_type() >= FIRST_NONSTRING_TYPE);
        let inobject_property_count = Map::get_in_object_properties(map.arrow());
        let is_inobject = property_index < inobject_property_count;
        let first_field_offset_in_storage: i32;
        let offset: i32;
        if is_inobject {
            first_field_offset_in_storage = Map::get_in_object_property_offset(map.arrow(), 0);
            offset = Map::get_in_object_property_offset(map.arrow(), property_index);
        } else {
            // Have to have these static asserts somewhere, why not here.
            first_field_offset_in_storage = PropertyArray::offset_of_data_start();
            property_index = property_index.wrapping_sub(inobject_property_count);
            offset = PropertyArray::offset_of_element_at(property_index);
        }
        let encoding = Self::field_encoding(representation);
        Self::with_is_inobject(is_inobject, offset, encoding, inobject_property_count, first_field_offset_in_storage)
    }

    /// Returns the index format accepted by the load_field_by_index instruction.
    /// (In-object: zero-based from (object start + JSObject::HEADER_SIZE),
    /// out-of-object: zero-based from OFFSET_OF_DATA_START(PropertyArray).)
    #[inline]
    pub unsafe fn get_load_by_field_index(self) -> i32 {
        // For efficiency, the LoadByFieldIndex instruction takes an index that is
        // optimized for quick access. If the property is inline, the index is
        // positive. If it's out-of-line, the encoded index is -raw_index - 1 to
        // disambiguate the zero out-of-line index from the zero inobject case.
        // The index itself is shifted up by one bit, the lower-most bit
        // signifying if the field is a mutable double box (1) or not (0).
        let mut result = self.offset_in_words();
        if self.is_inobject() {
            result = result.wrapping_sub(JSObject::HEADER_SIZE / TAGGED_SIZE);
        } else {
            result = result.wrapping_sub(PropertyArray::offset_of_data_start() / TAGGED_SIZE);
            result = result.wrapping_neg().wrapping_sub(1);
        }
        result = result << 1;
        if self.is_double() { result | 1 } else { result }
    }

    #[inline]
    pub unsafe fn for_descriptor(map: Tagged<Map>, descriptor_index: InternalIndex) -> Self {
        let details = DescriptorArray::get_details(
            Map::instance_descriptors_with_acquire_load_tag(map.arrow(), ACQUIRE_LOAD).arrow(),
            descriptor_index,
        );
        Self::for_details(map, details)
    }

    #[inline]
    pub unsafe fn for_details(map: Tagged<Map>, details: PropertyDetails) -> Self {
        let is_inobject = details.is_in_object();
        let offset = details.field_offset() as i32 * TAGGED_SIZE;
        let encoding = Self::field_encoding(details.representation());
        let inobject_property_count = Map::get_in_object_properties(map.arrow());
        let first_field_offset_in_storage: i32 = if is_inobject {
            Map::get_in_object_property_offset(map.arrow(), 0)
        } else {
            PropertyArray::offset_of_data_start()
        };
        Self::with_is_inobject(is_inobject, offset, encoding, inobject_property_count, first_field_offset_in_storage)
    }
}
