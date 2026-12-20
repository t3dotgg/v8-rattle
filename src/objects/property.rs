// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property.cc, src/objects/property.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kTaggedSize;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Name, DirectHandle_Object};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, FieldStorageLocation, PropertyAttributes, PropertyConstness, PropertyDetails,
    PropertyDetails_PrintMode, PropertyKind, PropertyLocation, READ_ONLY, Representation, property_constness,
    property_kind, property_location,
};
use crate::src::objects::smi::Smi;

pub unsafe fn op_shl_Representation_ref(os: *mut ostream, representation: *const Representation) -> *mut ostream {
    match (*representation).kind() {
        Representation::kNone => return op_shl_char_traits_i8_i8_ptr(os, c"none".as_ptr()),
        Representation::kSmi => return op_shl_char_traits_i8_i8_ptr(os, c"smi".as_ptr()),
        Representation::kDouble => return op_shl_char_traits_i8_i8_ptr(os, c"double".as_ptr()),
        Representation::kHeapObject => return op_shl_char_traits_i8_i8_ptr(os, c"heap-object".as_ptr()),
        Representation::kTagged => return op_shl_char_traits_i8_i8_ptr(os, c"tagged".as_ptr()),
        Representation::kWasmValue => return op_shl_char_traits_i8_i8_ptr(os, c"wasm-value".as_ptr()),
        Representation::kNumRepresentations => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_PropertyAttributes_ref(os: *mut ostream, attributes: *const PropertyAttributes) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr());
    op_shl_char_traits_i8_i8_ptr(
        os,
        if (*attributes as i32 & READ_ONLY as i32) == 0 {
            c"W".as_ptr() as *const [i8; 2]
        } else {
            c"_".as_ptr() as *const [i8; 2]
        } as *const i8,
    );
    op_shl_char_traits_i8_i8_ptr(
        os,
        if (*attributes as i32 & DONT_ENUM as i32) == 0 {
            c"E".as_ptr() as *const [i8; 2]
        } else {
            c"_".as_ptr() as *const [i8; 2]
        } as *const i8,
    );
    op_shl_char_traits_i8_i8_ptr(
        os,
        if (*attributes as i32 & DONT_DELETE as i32) == 0 {
            c"C".as_ptr() as *const [i8; 2]
        } else {
            c"_".as_ptr() as *const [i8; 2]
        } as *const i8,
    );
    op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
    os
}

pub unsafe fn op_shl(os: *mut ostream, constness: PropertyConstness) -> *mut ostream {
    match constness {
        property_constness::kMutable => return op_shl_char_traits_i8_i8_ptr(os, c"mutable".as_ptr()),
        property_constness::kConst => return op_shl_char_traits_i8_i8_ptr(os, c"const".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl Descriptor {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).key_ = DirectHandle_Name::new();
        (*this).value_ = MaybeObjectDirectHandle::new();
        (*this).details_ = PropertyDetails::new_Tagged_Smi(Smi::zero());
    }

    pub unsafe fn internal_ctor_DirectHandle_Name_MaybeObjectDirectHandle_ref_P_4fb0f(
        this: *mut Self,
        key: DirectHandle_Name,
        value: *const MaybeObjectDirectHandle,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        location: PropertyLocation,
        constness: PropertyConstness,
        representation: Representation,
        field_offset: i32,
        in_object: bool,
    ) {
        (*this).key_ = key;
        (*this).value_ = *value;
        (*this).details_ = PropertyDetails::internal_new_PropertyKind_PropertyAttributes_PropertyLocatio_a1a6b(
            kind,
            attributes,
            location,
            constness,
            representation,
            field_offset,
            in_object,
        );
    }

    pub unsafe fn internal_ctor_DirectHandle_Name_MaybeObjectDirectHandle_ref_P_dbf9d(
        this: *mut Self,
        key: DirectHandle_Name,
        value: *const MaybeObjectDirectHandle,
        details: PropertyDetails,
    ) {
        (*this).key_ = key;
        (*this).value_ = *value;
        (*this).details_ = details;
    }

    pub unsafe fn DataField(
        isolate: *mut Isolate,
        key: DirectHandle_Name,
        field_offset: i32,
        attributes: PropertyAttributes,
        representation: Representation,
        in_object: bool,
    ) -> Self {
        Self::DataField_DirectHandle_Name_i32_PropertyAttributes_Proper(
            key,
            field_offset,
            attributes,
            property_constness::kMutable,
            representation,
            &MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle_Object::new_FieldType(
                FieldType::Any_Isolate_ptr(isolate),
            )),
            in_object,
        )
    }

    pub unsafe fn DataField_DirectHandle_Name_i32_PropertyAttributes_Proper(
        key: DirectHandle_Name,
        field_offset: i32,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        wrapped_field_type: *const MaybeObjectDirectHandle,
        in_object: bool,
    ) -> Self {
        let details = PropertyDetails::internal_new_PropertyKind_PropertyAttributes_PropertyLocatio_a1a6b(
            property_kind::kData,
            attributes,
            property_location::kField,
            constness,
            representation,
            field_offset,
            in_object,
        );
        {
            let mut v_1 = rt::room!(Self);
            Self::internal_ctor_DirectHandle_Name_MaybeObjectDirectHandle_ref_P_dbf9d(
                &raw mut v_1,
                key,
                wrapped_field_type,
                details,
            );
            v_1
        }
    }

    pub unsafe fn DataConstant(
        key: DirectHandle_Name,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) -> Self {
        let mut t_2 = rt::room!(MaybeObjectDirectHandle);
        {
            let mut v_1 = rt::room!(Self);
            t_2 = MaybeObjectDirectHandle::new_DirectHandle_Object(value);
            Self::internal_ctor_DirectHandle_Name_MaybeObjectDirectHandle_ref_P_4fb0f(
                &raw mut v_1,
                key,
                &raw const t_2,
                property_kind::kData,
                attributes,
                property_location::kDescriptor,
                property_constness::kConst,
                Object::OptimalRepresentation(value.op_deref()),
                0,
                false,
            );
            v_1
        }
    }

    pub unsafe fn AccessorConstant(
        key: DirectHandle_Name,
        foreign: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) -> Self {
        let mut t_2 = rt::room!(MaybeObjectDirectHandle);
        {
            let mut v_1 = rt::room!(Self);
            t_2 = MaybeObjectDirectHandle::new_DirectHandle_Object(foreign);
            Self::internal_ctor_DirectHandle_Name_MaybeObjectDirectHandle_ref_P_4fb0f(
                &raw mut v_1,
                key,
                &raw const t_2,
                property_kind::kAccessor,
                attributes,
                property_location::kDescriptor,
                property_constness::kConst,
                Representation::Tagged(),
                0,
                false,
            );
            v_1
        }
    }
}

impl PropertyDetails {
    // Outputs PropertyDetails as a dictionary details.
    pub unsafe fn PrintAsSlowTo(this: *mut Self, os: *mut ostream, print_dict_index: bool) {
        op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
        if (*this).constness() == property_constness::kConst {
            op_shl_char_traits_i8_i8_ptr(os, c"const ".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            os,
            if (*this).kind() == property_kind::kData { c"data".as_ptr() } else { c"accessor".as_ptr() },
        );
        if print_dict_index {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c", dict_index: ".as_ptr()),
                (*this).dictionary_index(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_PropertyAttributes_ref(
                op_shl_char_traits_i8_i8_ptr(os, c", attrs: ".as_ptr()),
                &(*this).attributes(),
            ),
            c")".as_ptr(),
        );
    }

    // Outputs PropertyDetails as a descriptor array details.
    pub unsafe fn PrintAsFastTo(this: *mut Self, os: *mut ostream, mode: PropertyDetails_PrintMode) {
        op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
        if (*this).constness() == property_constness::kConst {
            op_shl_char_traits_i8_i8_ptr(os, c"const ".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            os,
            if (*this).kind() == property_kind::kData { c"data".as_ptr() } else { c"accessor".as_ptr() },
        );
        if (*this).location() == property_location::kField {
            op_shl_char_traits_i8_i8_ptr(os, c" field".as_ptr());
            if (mode & Self::kPrintOffsetInWords) != 0 {
                ostream::op_shl_u16(op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()), (*this).field_offset());
            }
            if (mode & Self::kPrintRepresentation) != 0 {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c":".as_ptr()),
                    (*this).representation().Mnemonic(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()),
                if (*this).is_in_object() { c"in-obj".as_ptr() } else { c"ooo".as_ptr() },
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(os, c" descriptor".as_ptr());
        }
        if (mode & Self::kPrintPointer) != 0 {
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c", p: ".as_ptr()), (*this).pointer());
        }
        if (mode & Self::kPrintAttributes) != 0 {
            op_shl_PropertyAttributes_ref(
                op_shl_char_traits_i8_i8_ptr(os, c", attrs: ".as_ptr()),
                &(*this).attributes(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

// Abstraction for elements in instance-descriptor arrays.
//
// Each descriptor has a key, property attributes, property type,
// property index (in the actual instance-descriptor array) and
// optionally a piece of data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Descriptor {
    pub key_: DirectHandle_Name,
    pub value_: MaybeObjectDirectHandle,
    pub details_: PropertyDetails,
}

impl Descriptor {
    #[inline]
    pub unsafe fn GetKey(this: *const Self) -> DirectHandle_Name { (*this).key_ }

    #[inline]
    pub unsafe fn GetValue(this: *const Self) -> MaybeObjectDirectHandle { (*this).value_ }

    #[inline]
    pub unsafe fn GetDetails(this: *const Self) -> PropertyDetails { (*this).details_ }

    #[inline]
    pub unsafe fn GetSortedKeyIndex(this: *const Self) -> i32 { (*this).details_.pointer() }

    #[inline]
    pub unsafe fn SetSortedKeyIndex(this: *mut Self, index: i32) {
        (*this).details_ = (*this).details_.set_pointer(index);
    }

    #[inline]
    pub unsafe fn DataField_DirectHandle_Name_FieldStorageLocation_Property(
        key: DirectHandle_Name,
        storage: FieldStorageLocation,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        wrapped_field_type: *const MaybeObjectDirectHandle,
    ) -> Self {
        Self::DataField_DirectHandle_Name_i32_PropertyAttributes_Proper(
            key,
            (storage.offset_in_words as i32).wrapping_mul(kTaggedSize),
            attributes,
            constness,
            representation,
            wrapped_field_type,
            storage.is_in_object,
        )
    }
}
