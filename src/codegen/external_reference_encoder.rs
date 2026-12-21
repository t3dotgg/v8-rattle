// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/external-reference-encoder.cc, src/codegen/external-reference-encoder.h

use crate::include::v8_maybe::{Maybe, New, just_copy, nothing};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_31, BitField};
use crate::src::base::platform::platform::OS;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::address_map::AddressToIndexHashMap;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceEncoder {
    pub map: Ptr<AddressToIndexHashMap>,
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
        BitField::<u32, 0, 31, u32>::encode::<{ BitField::<u32, 0, 31, u32>::MAX }, { BIT_FIELD_SHIFT_0 }>(index)
            | <BitField<bool, 31, 1>>::encode::<{ BIT_FIELD_SHIFT_31 }>(is_from_api)
    }

    #[inline]
    pub unsafe fn is_from_api(self) -> bool {
        <BitField<bool, 31, 1>>::decode::<{ <BitField<bool, 31, 1>>::MASK_BOOL }>(self.value)
    }

    #[inline]
    pub unsafe fn index(self) -> u32 {
        BitField::<u32, 0, 31, u32>::decode::<{ BitField::<u32, 0, 31, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
            self.value,
        )
    }
}

rt::forward!(ExternalReferenceEncoderValue as New: new() -> Self = Self::new);

impl ExternalReferenceEncoder {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().map = isolate.external_reference_map();
        if !self.map.is_null() {
            return;
        }
        let p = rt::operator_new(size_of::<AddressToIndexHashMap>()).cast::<AddressToIndexHashMap>();
        *p.m() = rt::zeroed!(AddressToIndexHashMap);
        p.construct();
        self.m().map = p;
        isolate.set_external_reference_map(self.map);
        // Add V8's external references.
        let table = isolate.external_reference_table();
        for i in 0..ExternalReferenceTable::SIZE as u32 {
            let addr = table.address(i);
            // Ignore duplicate references.
            // This can happen due to ICF. See http://crbug.com/726896.
            if self.map.get(addr).is_nothing() {
                self.map.set(addr, ExternalReferenceEncoderValue::encode(i, false));
            }
            // DCHECK(map->Get(addr).is_just());
        }
        // Add external references provided by the embedder.
        let api_references = isolate.api_external_references();
        if api_references.is_null() {
            return;
        }
        let mut i: u32 = 0;
        while *api_references.offset(i as isize) != 0 {
            let addr = *api_references.offset(i as isize) as usize;
            // Ignore duplicate references.
            // This can happen due to ICF. See http://crbug.com/726896.
            if self.map.get(addr).is_nothing() {
                self.map.set(addr, ExternalReferenceEncoderValue::encode(i, true));
            }
            // DCHECK(map->Get(addr).is_just());
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn try_encode(&self, address: usize) -> Maybe<ExternalReferenceEncoderValue> {
        let maybe_index = self.map.get(address);
        if maybe_index.is_nothing() {
            return nothing::<ExternalReferenceEncoderValue>();
        }
        let result = ExternalReferenceEncoderValue::with_raw(maybe_index.from_just());
        just_copy(result)
    }

    pub unsafe fn encode(&self, address: usize) -> ExternalReferenceEncoderValue {
        let maybe_index = self.map.get(address);
        if maybe_index.is_nothing() {
            let addr = Ptr::new(address as *mut rt::c_void);
            OS::print_error(c"Unknown external reference %p.\n".p(), rt::va!(addr));
            OS::print_error(c"%s\n".p(), rt::va!(ExternalReferenceTable::resolve_symbol(addr)));
            OS::abort();
        }
        let result = ExternalReferenceEncoderValue::with_raw(maybe_index.from_just());
        result
    }

    pub unsafe fn name_of_address(&self, isolate: Ptr<Isolate>, address: usize) -> Ptr<i8> {
        let mut maybe_index = self.map.get(address);
        if maybe_index.is_nothing() {
            maybe_index = self.map.get(ExternalReference::unwrap_redirection(address));
        }
        if maybe_index.is_nothing() {
            return c"<unknown>".p();
        }
        let value = ExternalReferenceEncoderValue::with_raw(maybe_index.from_just());
        if value.is_from_api() {
            return c"<from api>".p();
        }
        ExternalReferenceTable::name(value.index())
    }
}
