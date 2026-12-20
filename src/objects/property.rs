// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property.cc, src/objects/property.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::TAGGED_SIZE;
use crate::src::compiler::operator::OpShl;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, FieldStorageLocation, PropertyAttributes, PropertyConstness, PropertyDetails,
    PropertyDetailsPrintMode, PropertyKind, PropertyLocation, READ_ONLY, Representation, RepresentationKind,
};
use crate::src::objects::smi::Smi;

/// Abstraction for elements in instance-descriptor arrays.
///
/// Each descriptor has a key, property attributes, property type,
/// property index (in the actual instance-descriptor array) and
/// optionally a piece of data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Descriptor {
    pub key: DirectHandle<Name>,
    pub value: MaybeObjectDirectHandle,
    pub details: PropertyDetails,
}

impl Descriptor {
    #[inline]
    pub unsafe fn get_key(this: *const Self) -> DirectHandle<Name> { (*this).key }

    #[inline]
    pub unsafe fn get_value(this: *const Self) -> MaybeObjectDirectHandle { (*this).value }

    #[inline]
    pub unsafe fn get_details(this: *const Self) -> PropertyDetails { (*this).details }

    #[inline]
    pub unsafe fn get_sorted_key_index(this: *const Self) -> i32 { (*this).details.pointer() }

    #[inline]
    pub unsafe fn set_sorted_key_index(this: *mut Self, index: i32) {
        (*this).details = (*this).details.set_pointer(index);
    }

    #[inline]
    pub unsafe fn data_field(
        key: DirectHandle<Name>,
        storage: FieldStorageLocation,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        wrapped_field_type: *const MaybeObjectDirectHandle,
    ) -> Self {
        Self::data_field_i32(
            key,
            storage.offset_in_words as i32 * TAGGED_SIZE,
            attributes,
            constness,
            representation,
            wrapped_field_type,
            storage.is_in_object,
        )
    }
}

pub unsafe fn print_representation(os: *mut ostream, representation: *const Representation) -> *mut ostream {
    match (*representation).kind() {
        RepresentationKind::None => print_str(os, c"none".as_ptr()),
        RepresentationKind::Smi => print_str(os, c"smi".as_ptr()),
        RepresentationKind::Double => print_str(os, c"double".as_ptr()),
        RepresentationKind::HeapObject => print_str(os, c"heap-object".as_ptr()),
        RepresentationKind::Tagged => print_str(os, c"tagged".as_ptr()),
        RepresentationKind::WasmValue => print_str(os, c"wasm-value".as_ptr()),
        RepresentationKind::NumRepresentations => unreachable!(),
    }
}

rt::forward!(*mut ostream as OpShl<*const Representation>: op_shl(os: Self, representation: *const Representation) -> Self = print_representation);

pub unsafe fn print_property_attributes(os: *mut ostream, attributes: *const PropertyAttributes) -> *mut ostream {
    print_str(os, c"[".as_ptr());
    print_str(os, if (*attributes & READ_ONLY) == 0 { rt::literal(b"W\0") } else { rt::literal(b"_\0") } as *const i8); // writable
    print_str(os, if (*attributes & DONT_ENUM) == 0 { rt::literal(b"E\0") } else { rt::literal(b"_\0") } as *const i8); // enumerable
    print_str(
        os,
        if (*attributes & DONT_DELETE) == 0 { rt::literal(b"C\0") } else { rt::literal(b"_\0") } as *const i8,
    ); // configurable
    print_str(os, c"]".as_ptr());
    os
}

pub unsafe fn print_property_constness(os: *mut ostream, constness: PropertyConstness) -> *mut ostream {
    match constness {
        PropertyConstness::Mutable => print_str(os, c"mutable".as_ptr()),
        PropertyConstness::Const => print_str(os, c"const".as_ptr()),
    }
}

impl Descriptor {
    pub unsafe fn construct(this: *mut Self) {
        (*this).key = DirectHandle::new();
        (*this).value = MaybeObjectDirectHandle::new();
        (*this).details = PropertyDetails::from_smi(Smi::zero());
    }

    pub unsafe fn construct_with_key_and_kind(
        this: *mut Self,
        key: DirectHandle<Name>,
        value: *const MaybeObjectDirectHandle,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        location: PropertyLocation,
        constness: PropertyConstness,
        representation: Representation,
        field_offset: i32,
        in_object: bool,
    ) {
        (*this).key = key;
        (*this).value = *value;
        (*this).details = PropertyDetails::with_kind_and_location_and_field_offset(
            kind,
            attributes,
            location,
            constness,
            representation,
            field_offset,
            in_object,
        );
        // DCHECK(is_unique_name(*key));
        // DCHECK_IMPLIES(key->is_any_private(), !details.is_enumerable());
    }

    pub unsafe fn construct_with_key(
        this: *mut Self,
        key: DirectHandle<Name>,
        value: *const MaybeObjectDirectHandle,
        details: PropertyDetails,
    ) {
        (*this).key = key;
        (*this).value = *value;
        (*this).details = details;
        // DCHECK(is_unique_name(*key));
        // DCHECK_IMPLIES(key->is_any_private(), !details.is_enumerable());
    }

    pub unsafe fn data_field_isolate(
        isolate: *mut Isolate,
        key: DirectHandle<Name>,
        field_offset: i32,
        attributes: PropertyAttributes,
        representation: Representation,
        in_object: bool,
    ) -> Self {
        Self::data_field_i32(
            key,
            field_offset,
            attributes,
            PropertyConstness::Mutable,
            representation,
            &MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_direct_handle_field_type(
                FieldType::any_with_isolate(isolate),
            )),
            in_object,
        )
    }

    pub unsafe fn data_field_i32(
        key: DirectHandle<Name>,
        field_offset: i32,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        wrapped_field_type: *const MaybeObjectDirectHandle,
        in_object: bool,
    ) -> Self {
        // DCHECK(is_smi(*wrapped_field_type) || IsWeak(*wrapped_field_type));
        let details = PropertyDetails::with_kind_and_location_and_field_offset(
            PropertyKind::Data,
            attributes,
            PropertyLocation::Field,
            constness,
            representation,
            field_offset,
            in_object,
        );
        {
            rt::local!(v = Self::construct_with_key(key, wrapped_field_type, details));
            *v
        }
    }

    pub unsafe fn data_constant(
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> Self {
        let mut t = rt::room!(MaybeObjectDirectHandle);
        {
            rt::local!(v, Self);
            t = MaybeObjectDirectHandle::with_object(value);
            Self::construct_with_key_and_kind(
                v,
                key,
                &raw const t,
                PropertyKind::Data,
                attributes,
                PropertyLocation::Descriptor,
                PropertyConstness::Const,
                Object::optimal_representation(value.deref_object()),
                0,
                false,
            );
            *v
        }
    }

    pub unsafe fn accessor_constant(
        key: DirectHandle<Name>,
        foreign: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> Self {
        let mut t = rt::room!(MaybeObjectDirectHandle);
        {
            rt::local!(v, Self);
            t = MaybeObjectDirectHandle::with_object(foreign);
            Self::construct_with_key_and_kind(
                v,
                key,
                &raw const t,
                PropertyKind::Accessor,
                attributes,
                PropertyLocation::Descriptor,
                PropertyConstness::Const,
                Representation::tagged(),
                0,
                false,
            );
            *v
        }
    }
}

impl PropertyDetails {
    /// Outputs PropertyDetails as a dictionary details.
    pub unsafe fn print_as_slow_to(this: *mut Self, os: *mut ostream, print_dict_index: bool) {
        print_str(os, c"(".as_ptr());
        if matches!((*this).constness(), PropertyConstness::Const) {
            print_str(os, c"const ".as_ptr());
        }
        print_str(
            os,
            if matches!((*this).kind(), PropertyKind::Data) { c"data".as_ptr() } else { c"accessor".as_ptr() },
        );
        if print_dict_index {
            ostream::shl_i32(print_str(os, c", dict_index: ".as_ptr()), (*this).dictionary_index());
        }
        print_str(
            print_property_attributes(print_str(os, c", attrs: ".as_ptr()), &(*this).attributes()),
            c")".as_ptr(),
        );
    }

    /// Outputs PropertyDetails as a descriptor array details.
    pub unsafe fn print_as_fast_to(this: *mut Self, os: *mut ostream, mode: PropertyDetailsPrintMode) {
        print_str(os, c"(".as_ptr());
        if matches!((*this).constness(), PropertyConstness::Const) {
            print_str(os, c"const ".as_ptr());
        }
        print_str(
            os,
            if matches!((*this).kind(), PropertyKind::Data) { c"data".as_ptr() } else { c"accessor".as_ptr() },
        );
        if matches!((*this).location(), PropertyLocation::Field) {
            print_str(os, c" field".as_ptr());
            if (mode & Self::PRINT_OFFSET_IN_WORDS) != 0 {
                ostream::shl_u16(print_str(os, c" ".as_ptr()), (*this).field_offset());
            }
            if (mode & Self::PRINT_REPRESENTATION) != 0 {
                print_str(print_str(os, c":".as_ptr()), (*this).representation().mnemonic());
            }
            print_str(
                print_str(os, c", ".as_ptr()),
                if (*this).is_in_object() { c"in-obj".as_ptr() } else { c"ooo".as_ptr() },
            );
        } else {
            print_str(os, c" descriptor".as_ptr());
        }
        if (mode & Self::PRINT_POINTER) != 0 {
            ostream::shl_i32(print_str(os, c", p: ".as_ptr()), (*this).pointer());
        }
        if (mode & Self::PRINT_ATTRIBUTES) != 0 {
            print_property_attributes(print_str(os, c", attrs: ".as_ptr()), &(*this).attributes());
        }
        print_str(os, c")".as_ptr());
    }
}
