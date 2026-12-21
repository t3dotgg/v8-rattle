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
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, FieldStorageLocation, PropertyAttributes, PropertyConstness, PropertyDetails,
    PropertyDetailsPrintMode, PropertyKind, PropertyLocation, READ_ONLY, Representation, RepresentationKind,
};
use crate::src::objects::smi::Smi;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn get_key(&self) -> DirectHandle<Name> { self.key }

    #[inline]
    pub unsafe fn get_value(&self) -> MaybeObjectDirectHandle { self.value }

    #[inline]
    pub unsafe fn get_details(&self) -> PropertyDetails { self.details }

    #[inline]
    pub unsafe fn get_sorted_key_index(&self) -> i32 { self.details.pointer() }

    #[inline]
    pub unsafe fn set_sorted_key_index(&self, index: i32) { self.m().details = self.details.set_pointer(index); }

    #[inline]
    pub unsafe fn data_field(
        key: DirectHandle<Name>,
        storage: FieldStorageLocation,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        wrapped_field_type: Ptr<MaybeObjectDirectHandle>,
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

pub unsafe fn print_representation(os: Ptr<ostream>, representation: Ptr<Representation>) -> Ptr<ostream> {
    match representation.kind() {
        RepresentationKind::None => print_str(os, c"none".p()),
        RepresentationKind::Smi => print_str(os, c"smi".p()),
        RepresentationKind::Double => print_str(os, c"double".p()),
        RepresentationKind::HeapObject => print_str(os, c"heap-object".p()),
        RepresentationKind::Tagged => print_str(os, c"tagged".p()),
        RepresentationKind::WasmValue => print_str(os, c"wasm-value".p()),
        RepresentationKind::NumRepresentations => unreachable!(),
    }
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<Representation>>: op_shl(os: Self, representation: Ptr<Representation>) -> Self = print_representation);

pub unsafe fn print_property_attributes(os: Ptr<ostream>, attributes: Ptr<PropertyAttributes>) -> Ptr<ostream> {
    print_str(os, c"[".p());
    print_str(
        os,
        (if (*attributes & READ_ONLY) == 0 { Ptr::new(rt::literal(b"W\0")) } else { Ptr::new(rt::literal(b"_\0")) })
            .cast(),
    ); // writable
    print_str(
        os,
        (if (*attributes & DONT_ENUM) == 0 { Ptr::new(rt::literal(b"E\0")) } else { Ptr::new(rt::literal(b"_\0")) })
            .cast(),
    ); // enumerable
    print_str(
        os,
        (if (*attributes & DONT_DELETE) == 0 { Ptr::new(rt::literal(b"C\0")) } else { Ptr::new(rt::literal(b"_\0")) })
            .cast(),
    ); // configurable
    print_str(os, c"]".p());
    os
}

pub unsafe fn print_property_constness(os: Ptr<ostream>, constness: PropertyConstness) -> Ptr<ostream> {
    match constness {
        PropertyConstness::Mutable => print_str(os, c"mutable".p()),
        PropertyConstness::Const => print_str(os, c"const".p()),
    }
}

impl Descriptor {
    pub unsafe fn construct(&self) {
        self.m().key = <DirectHandle<Name>>::new();
        self.m().value = MaybeObjectDirectHandle::new();
        self.m().details = PropertyDetails::from_smi(Smi::zero());
    }

    pub unsafe fn construct_with_key_and_kind(
        &self,
        key: DirectHandle<Name>,
        value: Ptr<MaybeObjectDirectHandle>,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        location: PropertyLocation,
        constness: PropertyConstness,
        representation: Representation,
        field_offset: i32,
        in_object: bool,
    ) {
        self.m().key = key;
        self.m().value = *value;
        self.m().details = PropertyDetails::with_kind_and_location_and_field_offset(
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
        &self,
        key: DirectHandle<Name>,
        value: Ptr<MaybeObjectDirectHandle>,
        details: PropertyDetails,
    ) {
        self.m().key = key;
        self.m().value = *value;
        self.m().details = details;
        // DCHECK(is_unique_name(*key));
        // DCHECK_IMPLIES(key->is_any_private(), !details.is_enumerable());
    }

    pub unsafe fn data_field_isolate(
        isolate: Ptr<Isolate>,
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
            Ptr::to(&mut MaybeObjectDirectHandle::with_object(
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_field_type(FieldType::any_with_isolate(
                    isolate,
                )),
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
        wrapped_field_type: Ptr<MaybeObjectDirectHandle>,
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
        rt::local!(v = Self::construct_with_key(key, wrapped_field_type, details));
        *v
    }

    pub unsafe fn data_constant(
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> Self {
        let mut t = rt::room!(MaybeObjectDirectHandle);
        rt::local!(
            v = Self::construct_with_key_and_kind(
                key,
                {
                    t = MaybeObjectDirectHandle::with_object(value);
                    t.p()
                },
                PropertyKind::Data,
                attributes,
                PropertyLocation::Descriptor,
                PropertyConstness::Const,
                Object::optimal_representation(value.deref_object()),
                0,
                false
            )
        );
        *v
    }

    pub unsafe fn accessor_constant(
        key: DirectHandle<Name>,
        foreign: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> Self {
        let mut t = rt::room!(MaybeObjectDirectHandle);
        rt::local!(
            v = Self::construct_with_key_and_kind(
                key,
                {
                    t = MaybeObjectDirectHandle::with_object(foreign);
                    t.p()
                },
                PropertyKind::Accessor,
                attributes,
                PropertyLocation::Descriptor,
                PropertyConstness::Const,
                Representation::tagged(),
                0,
                false
            )
        );
        *v
    }
}

impl PropertyDetails {
    /// Outputs PropertyDetails as a dictionary details.
    pub unsafe fn print_as_slow_to(&self, os: Ptr<ostream>, print_dict_index: bool) {
        print_str(os, c"(".p());
        if matches!(self.constness(), PropertyConstness::Const) {
            print_str(os, c"const ".p());
        }
        print_str(os, if matches!(self.kind(), PropertyKind::Data) { c"data".p() } else { c"accessor".p() });
        if print_dict_index {
            print_str(os, c", dict_index: ".p()).shl_i32(self.dictionary_index());
        }
        print_str(
            print_property_attributes(print_str(os, c", attrs: ".p()), Ptr::to(&mut self.attributes())),
            c")".p(),
        );
    }

    /// Outputs PropertyDetails as a descriptor array details.
    pub unsafe fn print_as_fast_to(&self, os: Ptr<ostream>, mode: PropertyDetailsPrintMode) {
        print_str(os, c"(".p());
        if matches!(self.constness(), PropertyConstness::Const) {
            print_str(os, c"const ".p());
        }
        print_str(os, if matches!(self.kind(), PropertyKind::Data) { c"data".p() } else { c"accessor".p() });
        if matches!(self.location(), PropertyLocation::Field) {
            print_str(os, c" field".p());
            if (mode & Self::PRINT_OFFSET_IN_WORDS) != 0 {
                print_str(os, c" ".p()).shl_u16(self.field_offset());
            }
            if (mode & Self::PRINT_REPRESENTATION) != 0 {
                print_str(print_str(os, c":".p()), self.representation().mnemonic());
            }
            print_str(print_str(os, c", ".p()), if self.is_in_object() { c"in-obj".p() } else { c"ooo".p() });
        } else {
            print_str(os, c" descriptor".p());
        }
        if (mode & Self::PRINT_POINTER) != 0 {
            print_str(os, c", p: ".p()).shl_i32(self.pointer());
        }
        if (mode & Self::PRINT_ATTRIBUTES) != 0 {
            print_property_attributes(print_str(os, c", attrs: ".p()), Ptr::to(&mut self.attributes()));
        }
        print_str(os, c")".p());
    }
}
