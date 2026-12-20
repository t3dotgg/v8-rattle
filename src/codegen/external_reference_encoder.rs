// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/external-reference-encoder.cc, src/codegen/external-reference-encoder.h

use crate::experimental::redline::fast::scope::New;
use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_31, BitFieldBool31, BitFieldU32_0_31};
use crate::src::base::platform::platform::OS;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::address_map::{AddressToIndexHashMap, PointerToIndexHashMap};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceEncoder {
    pub map: *mut AddressToIndexHashMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceEncoderValue {
    pub value: u32,
}

impl ExternalReferenceEncoderValue {
    #[inline]
    pub unsafe fn with_raw(raw: u32) -> Self { Self { value: raw } }

    #[inline]
    pub unsafe fn new() -> Self { Self { value: 0 } }

    #[inline]
    pub unsafe fn encode(index: u32, is_from_api: bool) -> u32 {
        BitFieldU32_0_31::encode_u32::<{ BitFieldU32_0_31::MAX }, { BIT_FIELD_SHIFT_0 }>(index)
            | BitFieldBool31::encode_bool::<{ BIT_FIELD_SHIFT_31 }>(is_from_api)
    }

    #[inline]
    pub unsafe fn is_from_api(self) -> bool { BitFieldBool31::decode::<{ BitFieldBool31::MASK_BOOL }>(self.value) }

    #[inline]
    pub unsafe fn index(self) -> u32 {
        BitFieldU32_0_31::decode_u32_3::<{ BitFieldU32_0_31::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(self.value)
    }
}

impl New for ExternalReferenceEncoderValue {
    #[inline(always)]
    unsafe fn new() -> Self { ExternalReferenceEncoderValue::new() }
}

impl ExternalReferenceEncoder {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).map = Isolate::external_reference_map(isolate);
        if !(*this).map.is_null() {
            return;
        }
        let p = rt::operator_new(size_of::<AddressToIndexHashMap>()) as *mut AddressToIndexHashMap;
        *p = rt::zeroed!(AddressToIndexHashMap);
        AddressToIndexHashMap::construct(p);
        (*this).map = p;
        Isolate::set_external_reference_map(isolate, (*this).map);
        // Add V8's external references.
        let table = Isolate::external_reference_table(isolate);
        for i in 0..ExternalReferenceTable::SIZE as u32 {
            let addr = ExternalReferenceTable::address(table, i);
            // Ignore duplicate references.
            // This can happen due to ICF. See http://crbug.com/726896.
            if PointerToIndexHashMap::<usize>::get((*this).map as *const PointerToIndexHashMap<usize>, addr)
                .is_nothing()
            {
                PointerToIndexHashMap::<usize>::set(
                    (*this).map as *mut PointerToIndexHashMap<usize>,
                    addr,
                    ExternalReferenceEncoderValue::encode(i, false),
                );
            }
        }
        // Add external references provided by the embedder.
        let api_references = Isolate::api_external_references(isolate);
        if api_references.is_null() {
            return;
        }
        let mut i: u32 = 0;
        while *api_references.offset(i as isize) != 0 {
            let addr = *api_references.offset(i as isize) as usize;
            // Ignore duplicate references.
            // This can happen due to ICF. See http://crbug.com/726896.
            if PointerToIndexHashMap::<usize>::get((*this).map as *const PointerToIndexHashMap<usize>, addr)
                .is_nothing()
            {
                PointerToIndexHashMap::<usize>::set(
                    (*this).map as *mut PointerToIndexHashMap<usize>,
                    addr,
                    ExternalReferenceEncoderValue::encode(i, true),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn try_encode(this: *const Self, address: usize) -> Maybe<ExternalReferenceEncoderValue> {
        let maybe_index =
            PointerToIndexHashMap::<usize>::get((*this).map as *const PointerToIndexHashMap<usize>, address);
        if maybe_index.is_nothing() {
            return nothing::<ExternalReferenceEncoderValue>();
        }
        let result = ExternalReferenceEncoderValue::with_raw(Maybe::<u32>::from_just(&raw const maybe_index));
        just::<ExternalReferenceEncoderValue>(result)
    }

    pub unsafe fn encode(this: *const Self, address: usize) -> ExternalReferenceEncoderValue {
        let maybe_index =
            PointerToIndexHashMap::<usize>::get((*this).map as *const PointerToIndexHashMap<usize>, address);
        if maybe_index.is_nothing() {
            let addr = address as *mut rt::c_void;
            OS::print_error(c"Unknown external reference %p.\n".as_ptr(), rt::va!(addr));
            OS::print_error(c"%s\n".as_ptr(), rt::va!(ExternalReferenceTable::resolve_symbol(addr)));
            OS::abort();
        }
        let result = ExternalReferenceEncoderValue::with_raw(Maybe::<u32>::from_just(&raw const maybe_index));
        result
    }

    pub unsafe fn name_of_address(this: *const Self, isolate: *mut Isolate, address: usize) -> *const i8 {
        let mut maybe_index =
            PointerToIndexHashMap::<usize>::get((*this).map as *const PointerToIndexHashMap<usize>, address);
        if maybe_index.is_nothing() {
            maybe_index = PointerToIndexHashMap::<usize>::get(
                (*this).map as *const PointerToIndexHashMap<usize>,
                ExternalReference::unwrap_redirection(address),
            );
        }
        if maybe_index.is_nothing() {
            return c"<unknown>".as_ptr();
        }
        let value = ExternalReferenceEncoderValue::with_raw(Maybe::<u32>::from_just(&raw const maybe_index));
        if value.is_from_api() {
            return c"<from api>".as_ptr();
        }
        ExternalReferenceTable::name(value.index())
    }
}
